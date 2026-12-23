#!/usr/bin/env python3
"""Package, smoke and attach the release binaries (issue #522, proposed
decision 0159). Python 3.9+ standard library only.

  check-tag   refuse unless the triggering ref is exactly v<Cargo version>
  package     one archive from one built binary and the checkout's documents
  smoke       unpack an archive and run its binary on its own architecture;
              the last act of a pass is the receipt `<archive>.sha256`
  attach      put the four smoked archives, then SHA256SUMS, on the release
  selftest    every arm offline: stand-in binaries, a stand-in `gh`, loopback

This script holds no version grammar: `check-tag` compares strings, and the
attaching job runs publish-guard.sh, which owns the semver and exact-ref
refusals. Every doubt is a refusal: exit 1 with one line on stderr. `attach`
never overwrites and never deletes. Checksums prove integrity, not origin;
nothing here signs anything.
"""

import argparse
import collections
import gzip
import hashlib
import http.client
import io
import json
import os
import pathlib
import platform
import posixpath
import re
import shutil
import signal
import smtplib
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import urllib.parse
import zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
Target = collections.namedtuple("Target", "system machines format cpu")
# The one list of what a release carries. `machines` are the platform.machine()
# answers of a host that runs the target natively; `cpu` is the ELF e_machine
# or the Mach-O cputype its header must carry.
TARGETS = {
    "aarch64-apple-darwin": Target("Darwin", ("arm64",), "macho", 0x0100000C),
    "aarch64-unknown-linux-musl": Target("Linux", ("aarch64", "arm64"), "elf", 183),
    "x86_64-apple-darwin": Target("Darwin", ("x86_64",), "macho", 0x01000007),
    "x86_64-unknown-linux-musl": Target("Linux", ("x86_64",), "elf", 62),
}
DOC_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "README.md")
SUMS = "SHA256SUMS"
# Every macOS ships these; a path anywhere else (Homebrew, @rpath) would make
# the archive work on the build runner only.
SYSTEM_DYLIBS = ("/usr/lib/", "/System/Library/")

START_DEADLINE = 60.0
# Beyond the server's own 10 s drain.
STOP_DEADLINE = 30.0
API_TIMEOUT = 60.0
UPLOAD_TIMEOUT = 120.0
# How long a draft this run created may take to appear in the release list.
RELIST_DEADLINE = 30.0


class Refusal(Exception):
    """A named reason not to go on."""


def archive_name(version, target):
    return "swarmail-%s-%s.tar.gz" % (version, target)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def read_regular(path):
    """The bytes of a regular file; a symlink or anything else refuses."""
    path = pathlib.Path(path)
    try:
        if not stat.S_ISREG(os.lstat(path).st_mode):
            raise Refusal("%s is not a regular file" % path)
        return path.read_bytes()
    except OSError as error:
        raise Refusal("%s is unreadable: %s" % (path, error))


def write_new(path, data):
    """Write a file that must not exist yet."""
    try:
        with open(path, "xb") as handle:
            handle.write(data)
    except FileExistsError:
        raise Refusal("%s already exists" % path)


# ---- version and tag ----


def cargo_version(root):
    """`version` of Cargo.toml's [package] table (no tomllib before 3.11)."""
    table, found = None, []
    for line in read_regular(pathlib.Path(root) / "Cargo.toml").decode("utf-8").splitlines():
        if line.startswith("["):
            table = line.strip()
        elif table == "[package]":
            match = re.match(r'version\s*=\s*"([^"]*)"', line)
            if match:
                found.append(match.group(1))
    if len(found) != 1 or not found[0] or re.search(r"[\s/\\]", found[0]):
        raise Refusal("Cargo.toml [package] carries no single usable version: %r" % found)
    return found[0]


def check_tag(version, env):
    """The tag, when the triggering ref is exactly v<Cargo version>."""
    tag = "v" + version
    ref, name = env.get("GITHUB_REF"), env.get("GITHUB_REF_NAME")
    if ref != "refs/tags/" + tag:
        raise Refusal("GITHUB_REF %r is not 'refs/tags/%s'" % (ref, tag))
    if name != tag:
        raise Refusal("GITHUB_REF_NAME %r is not %r" % (name, tag))
    return tag


# ---- the archive ----


def known_target(target):
    if target not in TARGETS:
        raise Refusal("unknown target %r; expected one of %s" % (target, ", ".join(sorted(TARGETS))))
    return TARGETS[target]


def build_archive(version, target, binary, docs):
    """The archive's bytes. Owners, times and order are fixed and the gzip
    header carries no time, so the same inputs give the same bytes."""
    top = "swarmail-%s-%s" % (version, target)
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        directory = tarfile.TarInfo(top)
        directory.type, directory.mode = tarfile.DIRTYPE, 0o755
        tar.addfile(directory)
        for name, mode, data in [("swarmail", 0o755, binary)] + [(n, 0o644, docs[n]) for n in DOC_FILES]:
            member = tarfile.TarInfo(top + "/" + name)
            member.mode, member.size = mode, len(data)
            tar.addfile(member, io.BytesIO(data))
    packed = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=packed, compresslevel=6, mtime=0) as out:
        out.write(raw.getvalue())
    return packed.getvalue()


def package(binary, target, out_dir, root):
    known_target(target)
    version = cargo_version(root)
    data = read_regular(binary)
    if not data:
        raise Refusal("%s is empty" % binary)
    docs = {name: read_regular(pathlib.Path(root) / name) for name in DOC_FILES}
    out_dir = pathlib.Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    path = out_dir / archive_name(version, target)
    write_new(path, build_archive(version, target, data, docs))
    return path


def open_archive(path, target, root):
    """(archive digest, archive size, binary bytes) of an archive that is
    intact and holds exactly what `package` puts in one."""
    known_target(target)
    path = pathlib.Path(path)
    version = cargo_version(root)
    if path.name != archive_name(version, target):
        raise Refusal("%s is not named %s" % (path.name, archive_name(version, target)))
    packed = read_regular(path)
    # The whole stream first, so its CRC and length are checked: tarfile alone
    # reads past a damaged payload or a cut trailer without a word.
    try:
        raw = gzip.decompress(packed)
    except (OSError, EOFError, zlib.error) as error:
        raise Refusal("%s is corrupted: %s" % (path.name, error))
    top = "swarmail-%s-%s" % (version, target)
    expected = [(top, "directory", 0o755), (top + "/swarmail", "file", 0o755)]
    expected += [("%s/%s" % (top, name), "file", 0o644) for name in DOC_FILES]
    files = {}
    try:
        with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as tar:
            layout = []
            for member in tar.getmembers():
                kind = "directory" if member.isdir() else "file" if member.isreg() else "special"
                layout.append((member.name, kind, member.mode))
                if kind == "file":
                    files[member.name] = tar.extractfile(member).read()
    except (tarfile.TarError, OSError, EOFError) as error:
        raise Refusal("%s holds no readable tar: %s" % (path.name, error))
    if layout != expected:
        raise Refusal("%s holds %r, not exactly %r" % (path.name, layout, expected))
    for name in DOC_FILES:
        if files[top + "/" + name] != read_regular(pathlib.Path(root) / name):
            raise Refusal("%s: %s differs from the checkout's" % (path.name, name))
    return sha256(packed), len(packed), files[top + "/swarmail"]


# ---- the binary's own headers ----


def check_elf(data, cpu):
    """A 64-bit little-endian ELF executable for `cpu` with no interpreter and
    no needed library: static, a static PIE included."""
    if data[:4] != b"\x7fELF" or data[4:6] != b"\x02\x01":
        raise Refusal("not a 64-bit little-endian ELF binary")
    kind, machine = struct.unpack_from("<HH", data, 16)
    if kind not in (2, 3):
        raise Refusal("ELF type %d is not an executable" % kind)
    if machine != cpu:
        raise Refusal("wrong architecture: ELF e_machine %d, expected %d" % (machine, cpu))
    offset = struct.unpack_from("<Q", data, 32)[0]
    size, count = struct.unpack_from("<HH", data, 54)
    loads = 0
    for index in range(count):
        base = offset + index * size
        segment = struct.unpack_from("<I", data, base)[0]
        start = struct.unpack_from("<Q", data, base + 8)[0]
        length = struct.unpack_from("<Q", data, base + 32)[0]
        loads += segment == 1
        if segment == 3:
            raise Refusal("not static: the ELF names a dynamic loader (PT_INTERP)")
        if segment == 2:
            for entry in range(start, start + length, 16):
                tag = struct.unpack_from("<q", data, entry)[0]
                if tag == 0:
                    break
                if tag == 1:
                    raise Refusal("not static: the ELF needs a shared library (DT_NEEDED)")
    if not loads:
        raise Refusal("the ELF loads nothing (no PT_LOAD)")


def check_macho(data, cpu):
    """A 64-bit Mach-O executable for `cpu` that links system libraries only."""
    if data[:4] != b"\xcf\xfa\xed\xfe":
        raise Refusal("not a 64-bit Mach-O binary")
    machine, _, kind, count = struct.unpack_from("<IIII", data, 4)
    if kind != 2:
        raise Refusal("Mach-O type %d is not an executable" % kind)
    if machine != cpu:
        raise Refusal("wrong architecture: Mach-O cputype %#x, expected %#x" % (machine, cpu))
    base = 32
    for _ in range(count):
        command, size = struct.unpack_from("<II", data, base)
        if size < 8:
            raise Refusal("a malformed Mach-O load command")
        # LC_LOAD_DYLIB and its weak, re-exported, lazy and upward forms.
        if command & 0x7FFFFFFF in (0x0C, 0x18, 0x1F, 0x20, 0x23):
            name = struct.unpack_from("<I", data, base + 8)[0]
            path = data[base + name : base + size].split(b"\0")[0].decode("utf-8", "replace")
            if not path.startswith(SYSTEM_DYLIBS) or posixpath.normpath(path) != path:
                raise Refusal("links %r, which is not a system library" % path)
        base += size


def check_headers(data, target):
    expected = known_target(target)
    try:
        (check_elf if expected.format == "elf" else check_macho)(data, expected.cpu)
    except struct.error as error:
        raise Refusal("a truncated %s binary: %s" % (expected.format, error))


# ---- the live smoke ----


class Server:
    """A `serve` process whose two pipes are drained from start to exit, so it
    can never block on a full pipe and no line is lost to a buffer."""

    def __init__(self, binary, env, cwd):
        self.changed = threading.Condition()
        self.output = {"stdout": b"", "stderr": b""}
        self.open = 2
        self.process = subprocess.Popen(
            [str(binary), "serve"], env=env, cwd=str(cwd),
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        )
        self.drains = [threading.Thread(target=self._drain, args=(name, getattr(self.process, name)), daemon=True)
                       for name in self.output]
        for drain in self.drains:
            drain.start()

    def _drain(self, name, pipe):
        with pipe:
            while True:
                data = os.read(pipe.fileno(), 65536)
                with self.changed:
                    self.output[name] += data
                    self.open -= not data
                    self.changed.notify_all()
                if not data:
                    return

    def log(self):
        with self.changed:
            return "".join("\n[%s] %s" % (k, v.decode("utf-8", "replace")) for k, v in self.output.items())

    def ports(self, deadline):
        """The bound loopback ports, from the startup line's `smtp=`, `pop3=`
        and `http=` fields (decision 0029 §4), never from its prose."""
        with self.changed:
            while True:
                for line in self.output["stdout"].split(b"\n")[:-1]:
                    found = [re.search(rb"\b" + key + rb"=127\.0\.0\.1:([1-9][0-9]*)(?=\s|$)", line)
                             for key in (b"smtp", b"pop3", b"http")]
                    if all(found):
                        return [int(match.group(1)) for match in found]
                left = deadline - time.monotonic()
                if self.open == 0 or left <= 0:
                    break
                self.changed.wait(left)
        raise Refusal("the binary printed no startup line with its ports" + self.log())

    def pause(self):
        """A short wait between two readiness polls, cut by any output."""
        with self.changed:
            self.changed.wait(0.05)

    def close(self):
        """Cleanup only: a killed server is never a pass."""
        if self.process.poll() is None:
            self.process.kill()
        self.process.wait()
        for drain in self.drains:
            drain.join(timeout=5)


def http_get(port, path, timeout):
    # http.client reads no proxy variable, so this can only be the loopback.
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=timeout)
    try:
        connection.request("GET", path)
        response = connection.getresponse()
        return response.status, response.read()
    finally:
        connection.close()


def live_smoke(binary, version, start_deadline=START_DEADLINE, stop_deadline=STOP_DEADLINE):
    """Run the binary as a stranger would: nothing inherited, an empty
    directory, ephemeral loopback ports."""
    binary = pathlib.Path(binary).resolve()
    env = {
        "SWARMAIL_SMTP_LISTEN": "127.0.0.1:0",
        "SWARMAIL_POP3_LISTEN": "127.0.0.1:0",
        "SWARMAIL_HTTP_LISTEN": "127.0.0.1:0",
        "RUST_LOG": "info",
    }
    with tempfile.TemporaryDirectory(prefix="swarmail-smoke-") as cwd:
        try:
            shown = subprocess.run([str(binary), "--version"], env=env, cwd=cwd, stdin=subprocess.DEVNULL,
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=START_DEADLINE)
        except (OSError, subprocess.TimeoutExpired) as error:
            raise Refusal("the binary did not run: %s" % error)
        if shown.returncode != 0 or shown.stdout != ("swarmail %s\n" % version).encode():
            raise Refusal("--version answered %r (exit %d), not 'swarmail %s'"
                          % (shown.stdout, shown.returncode, version))
    with tempfile.TemporaryDirectory(prefix="swarmail-smoke-") as cwd:
        server = Server(binary, env, cwd)
        try:
            exchange_one_mail(server, time.monotonic() + start_deadline)
            server.process.send_signal(signal.SIGTERM)
            try:
                status = server.process.wait(timeout=stop_deadline)
            except subprocess.TimeoutExpired:
                raise Refusal("still running %.0f s after SIGTERM%s" % (stop_deadline, server.log()))
            if status != 0:
                raise Refusal("SIGTERM ended the binary with status %d, not 0%s" % (status, server.log()))
        finally:
            server.close()


def connect_when_ready(server, smtp_port, http_port, deadline):
    """An SMTP session, once /healthz answers 200 and NOOP answers 250."""
    while True:
        smtp = None
        try:
            status, _ = http_get(http_port, "/healthz", 5)
            if status == 200:
                # local_hostname: no name lookup on the runner.
                smtp = smtplib.SMTP("127.0.0.1", smtp_port, local_hostname="smoke.invalid", timeout=20)
                if smtp.noop()[0] == 250:
                    return smtp
            seen = "/healthz answered %d" % status if smtp is None else "NOOP was not answered 250"
        except (OSError, http.client.HTTPException, smtplib.SMTPException) as error:
            seen = repr(error)
        if smtp is not None:
            smtp.close()
        if server.process.poll() is not None or time.monotonic() >= deadline:
            raise Refusal("not ready within the deadline: %s%s" % (seen, server.log()))
        server.pause()


def exchange_one_mail(server, deadline):
    smtp_port, _, http_port = server.ports(deadline)
    smtp = connect_when_ready(server, smtp_port, http_port, deadline)
    marker = "release-smoke-%d" % os.getpid()
    try:
        smtp.login("smoke", "smoke")
        smtp.mail("smoke@x.io")
        smtp.rcpt("rcpt@x.io")
        code, reply = smtp.data(("From: smoke@x.io\r\nTo: rcpt@x.io\r\nSubject: %s\r\n\r\n%s\r\n"
                                 % (marker, marker)).encode())
        if code != 250:
            raise Refusal("DATA answered %d %r, not 250" % (code, reply))
        # Exactly one GET. A 250 means the mail is already queryable (decision
        # 0001); asking again would hide the day it is not.
        status, body = http_get(http_port, "/api/v1/inboxes/smoke/messages?limit=250", 20)
        subjects = [mail.get("subject") for mail in json.loads(body)["emails"]] if status == 200 else None
        if subjects != [marker]:
            raise Refusal("the first read after the 250 answered %d with subjects %r, not [%r]"
                          % (status, subjects, marker))
        smtp.quit()
    except (OSError, http.client.HTTPException, smtplib.SMTPException, ValueError, KeyError,
            TypeError, AttributeError) as error:
        raise Refusal("the mail exchange failed: %r%s" % (error, server.log()))
    finally:
        smtp.close()


def receipt_path(archive):
    return pathlib.Path(str(archive) + ".sha256")


def smoke(archive, target, root):
    archive = pathlib.Path(archive)
    expected = known_target(target)
    receipt = receipt_path(archive)
    if os.path.lexists(receipt):
        raise Refusal("%s already exists; a receipt is written once, by the smoke that earned it" % receipt)
    digest, _, binary = open_archive(archive, target, root)
    check_headers(binary, target)
    if platform.system() != expected.system or platform.machine() not in expected.machines:
        raise Refusal("this host is %s/%s, which does not run %s natively"
                      % (platform.system(), platform.machine(), target))
    with tempfile.TemporaryDirectory(prefix="swarmail-unpacked-") as unpacked:
        path = pathlib.Path(unpacked) / "swarmail"
        path.write_bytes(binary)
        path.chmod(0o755)
        live_smoke(path, cargo_version(root))
    write_new(receipt, (digest + "\n").encode())
    return digest


# ---- the release ----


Asset = collections.namedtuple("Asset", "path size digest")


def smoked_set(directory, root):
    """The four archives, each intact and each the bytes its receipt names."""
    directory, version = pathlib.Path(directory), cargo_version(root)
    names = {target: archive_name(version, target) for target in TARGETS}
    expected = sorted(list(names.values()) + [name + ".sha256" for name in names.values()])
    try:
        present = sorted(os.listdir(directory))
    except OSError as error:
        raise Refusal("%s is unreadable: %s" % (directory, error))
    if present != expected:
        raise Refusal("%s does not hold exactly the four archives and their receipts: missing %s, unexpected %s"
                      % (directory, sorted(set(expected) - set(present)), sorted(set(present) - set(expected))))
    assets = []
    for target, name in names.items():
        digest, size, binary = open_archive(directory / name, target, root)
        try:
            check_headers(binary, target)
        except Refusal as error:
            raise Refusal("%s: %s" % (name, error))
        if read_regular(receipt_path(directory / name)) != (digest + "\n").encode():
            raise Refusal("%s is not the archive its receipt says was smoked" % name)
        assets.append(Asset(directory / name, size, digest))
    return sorted(assets, key=lambda asset: asset.path.name)


def sums_text(assets):
    return "".join("%s  %s\n" % (asset.digest, asset.path.name) for asset in assets)


def field(answer, name, kind):
    value = answer.get(name)
    if not isinstance(value, kind) or (kind is int and isinstance(value, bool)):
        raise Refusal("the answer's %r is %r, not a %s" % (name, value, kind.__name__))
    return value


class GitHub:
    """`gh api`, every call bounded, every unexpected answer a refusal."""

    def __init__(self, repo, command="gh", api_timeout=API_TIMEOUT):
        # A segment of dots alone would walk out of repos/{owner}/{name}.
        if (not re.match(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\Z", repo)
                or any(not segment.strip(".") for segment in repo.split("/"))):
            raise Refusal("%r is not an owner/name repository" % repo)
        self.repo, self.command, self.api_timeout = repo, str(command), api_timeout

    def call(self, method, endpoint, expected, extra=(), payload=b"", timeout=None):
        command = [self.command, "api", "--method", method, "-H", "Accept: application/vnd.github+json",
                   "-H", "X-GitHub-Api-Version: 2022-11-28", *extra, endpoint]
        what = "%s %s" % (method, endpoint)
        try:
            done = subprocess.run(command, input=payload, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                  timeout=timeout or self.api_timeout)
        except subprocess.TimeoutExpired:
            raise Refusal("%s: no answer within the timeout" % what)
        except OSError as error:
            raise Refusal("%s: gh did not run: %s" % (what, error))
        if done.returncode != 0:
            raise Refusal("%s: gh exited %d: %s"
                          % (what, done.returncode, done.stderr.decode("utf-8", "replace").strip()))
        try:
            answer = json.loads(done.stdout)
        except ValueError:
            raise Refusal("%s: the answer is not JSON" % what)
        if not isinstance(answer, expected):
            raise Refusal("%s: the answer is not a JSON %s" % (what, "list" if expected is list else "object"))
        return answer

    def pages(self, endpoint):
        items, page = [], 1
        while True:
            batch = self.call("GET", "%s?per_page=100&page=%d" % (endpoint, page), list)
            if not all(isinstance(item, dict) for item in batch):
                raise Refusal("GET %s: the answer lists something that is not an object" % endpoint)
            items += batch
            if len(batch) < 100:
                return items
            page += 1

    def tag_commit(self, tag):
        answer = self.call("GET", "repos/%s/commits/%s" % (self.repo, urllib.parse.quote(tag, safe="")), dict)
        return field(answer, "sha", str)

    def releases(self, tag):
        """Every release of `tag`, drafts included: /releases/tags/<tag>
        answers 404 for a draft, which would read as "none"."""
        found = self.pages("repos/%s/releases" % self.repo)
        return [release for release in found if field(release, "tag_name", str) == tag]

    def create_draft(self, tag, commit, body, prerelease):
        payload = json.dumps({"tag_name": tag, "target_commitish": commit, "name": tag,
                              "body": body, "draft": True, "prerelease": prerelease}).encode()
        answer = self.call("POST", "repos/%s/releases" % self.repo, dict, ("--input", "-"), payload)
        if field(answer, "tag_name", str) != tag or field(answer, "draft", bool) is not True:
            raise Refusal("the created release is not a draft of %s" % tag)
        if field(answer, "prerelease", bool) is not prerelease:
            raise Refusal("the created draft of %s has prerelease %s, not %s"
                          % (tag, answer["prerelease"], prerelease))
        return field(answer, "id", int)

    def assets(self, release):
        found = self.pages("repos/%s/releases/%d/assets" % (self.repo, release))
        return [(field(asset, "name", str), asset) for asset in found]

    def upload(self, release, asset, content_type):
        endpoint = "https://uploads.github.com/repos/%s/releases/%d/assets?name=%s" % (
            self.repo, release, urllib.parse.quote(asset.path.name, safe=""))
        extra = ("-H", "Content-Type: " + content_type, "--input", str(asset.path))
        same_asset(asset, self.call("POST", endpoint, dict, extra, timeout=UPLOAD_TIMEOUT))


def same_asset(asset, answer):
    """The stored asset is whole and is the local file."""
    name = asset.path.name
    if field(answer, "name", str) != name:
        raise Refusal("GitHub stored %s as %r" % (name, answer["name"]))
    if field(answer, "state", str) != "uploaded" or field(answer, "size", int) != asset.size:
        raise Refusal("GitHub holds %s as %r with %r bytes, not uploaded with %d"
                      % (name, answer["state"], answer["size"], asset.size))
    if answer.get("digest") is not None and answer["digest"] != "sha256:" + asset.digest:
        raise Refusal("GitHub's digest of %s is %r, not sha256:%s" % (name, answer["digest"], asset.digest))


def read_back(github, release, assets):
    stored = github.assets(release)
    for asset in assets:
        found = [answer for name, answer in stored if name == asset.path.name]
        if len(found) != 1:
            raise Refusal("the release holds %d assets named %s, not 1" % (len(found), asset.path.name))
        same_asset(asset, found[0])


def only_release(github, tag, release, deadline):
    """The tag has this one release. Another one is a refusal at once; a new
    draft gets until the deadline to appear in the list."""
    while True:
        found = [field(answer, "id", int) for answer in github.releases(tag)]
        if found == [release]:
            return
        if found or time.monotonic() >= deadline:
            raise Refusal("%s names the releases %s, not only %d" % (tag, found, release))
        time.sleep(0.5)


def checkout_head(root):
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
    done = subprocess.run(["git", "-C", str(root), "rev-parse", "--verify", "HEAD"], env=env,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=API_TIMEOUT)
    if done.returncode != 0:
        raise Refusal("the checkout's HEAD is unreadable: %s" % done.stderr.decode("utf-8", "replace").strip())
    return done.stdout.decode().strip()


def attach(directory, root, env, github):
    version = cargo_version(root)
    tag = check_tag(version, env)
    archives = smoked_set(directory, root)
    head = checkout_head(root)
    commit = github.tag_commit(tag)
    if commit != head:
        raise Refusal("%s names commit %s, but these binaries were built from %s" % (tag, commit, head))
    found = github.releases(tag)
    if len(found) > 1:
        raise Refusal("%s has %d releases; remove the extra ones by hand" % (tag, len(found)))
    names = [asset.path.name for asset in archives] + [SUMS]
    if found:
        release = field(found[0], "id", int)
        taken = sorted(set(names) & {name for name, _ in github.assets(release)})
        if taken:
            raise Refusal("the %s release already has %s; nothing is overwritten" % (tag, ", ".join(taken)))
    # From here on GitHub is written to. Whatever stops the run before the
    # last upload leaves no SHA256SUMS, which is how an incomplete set reads.
    # A failure of the last upload, or of the read-back after it, can leave
    # one: only a green job says that the set is complete. Nothing serializes
    # two runs for one tag (decision 0019 refused that). The upload order is
    # what keeps them apart on one release: both start with the same name,
    # and GitHub takes a name once.
    try:
        if not found:
            notes = pathlib.Path(root) / "docs" / "releases" / (tag + ".md")
            body = read_regular(notes).decode("utf-8") if os.path.lexists(notes) else ""
            # The guard has judged the version before this: it refuses build
            # metadata, so a hyphen can only start a prerelease part.
            release = github.create_draft(tag, commit, body, "-" in version)
            only_release(github, tag, release, time.monotonic() + RELIST_DEADLINE)
        for asset in archives:
            github.upload(release, asset, "application/gzip")
        read_back(github, release, archives)
        only_release(github, tag, release, 0)
        with tempfile.TemporaryDirectory(prefix="swarmail-sums-") as scratch:
            text = sums_text(archives).encode()
            sums = Asset(pathlib.Path(scratch) / SUMS, len(text), sha256(text))
            write_new(sums.path, text)
            github.upload(release, sums, "text/plain")
            read_back(github, release, archives + [sums])
    except Refusal as error:
        raise Refusal("%s\nThe %s release may now be incomplete. Even if it has a %s, its files must not be used "
                      "until this job is green or you have cleaned up. First check that no other run for this tag "
                      "is still running or already green: the files may be that run's. Then delete the partial "
                      "files, or the partial draft, by hand and re-run the failed jobs "
                      "(docs/guide/publishing.md)." % (error, tag, SUMS))
    return "added to the existing release" if found else "created a draft", names


# ---- selftest ----


# What the documents tell a reader to run, with $archive set. The macOS form
# is separate because its shasum has no --ignore-missing.
VERIFY_COMMANDS = {
    "sha256sum": "sha256sum -c --ignore-missing SHA256SUMS",
    "shasum": 'grep "  $archive$" SHA256SUMS | shasum -a 256 -c -',
}

# A stand-in `gh`: GitHub's answers from state.json, every call recorded, and
# one planned fault. Flags and endpoints it does not know are an error, so the
# script cannot drift from what is proved here. `started` records each start
# before anything is judged; `calls` only what was understood. The `answer-*`
# faults spoil what an upload answers, `short` to `lost` what is stored.
FAKE_GH = r'''
import hashlib, json, os, pathlib, re, signal, sys
here = pathlib.Path(__file__).resolve().parent
with open(here / "started", "a") as started:
    started.write(json.dumps(sys.argv[1:]) + "\n")
state = json.loads((here / "state.json").read_text())
args = sys.argv[1:]
assert args[:2] == ["api", "--method"], args
method, rest, headers, source, endpoint = args[2], args[3:], [], None, None
while rest:
    word = rest.pop(0)
    if word == "-H": headers.append(rest.pop(0))
    elif word == "--input": source = rest.pop(0)
    else:
        assert endpoint is None and not word.startswith("-"), args
        endpoint = word
assert headers[:2] == ["Accept: application/vnd.github+json", "X-GitHub-Api-Version: 2022-11-28"], headers
repo, upload = "repos/o/r", "https://uploads.github.com/repos/o/r"
path, _, query = endpoint.partition("?")
def page(items):
    number = int(re.fullmatch(r"per_page=100&page=(\d+)", query).group(1))
    return items[(number - 1) * 100 : number * 100]
def release(number):
    return next(r for r in state["releases"] if r["id"] == int(number))
kind, answer = None, None
if method == "GET" and path == repo + "/commits/" + state["tag"]:
    kind, answer = "commit", {"sha": state["commit"]}
elif method == "GET" and path == repo + "/releases":
    kind, answer = "list", page(state["releases"])
elif method == "POST" and path == repo + "/releases":
    kind, body = "create", json.load(sys.stdin)
    answer = {"id": 77, "tag_name": body["tag_name"], "draft": body["draft"],
              "prerelease": body["prerelease"], "assets": [], "request": body}
    state["releases"].insert(0, answer)
    if state.get("rival"):
        state["releases"].insert(0, {"id": 78, "tag_name": body["tag_name"], "draft": False, "assets": []})
elif method == "GET" and re.fullmatch(repo + r"/releases/\d+/assets", path):
    kind, answer = "assets", page(release(path.split("/")[4])["assets"])
elif method == "POST" and re.fullmatch(re.escape(upload) + r"/releases/\d+/assets", path):
    kind, data = "upload", pathlib.Path(source).read_bytes()
    name = re.fullmatch(r"name=([\w.-]+)", query).group(1)
    assert headers[2:] == ["Content-Type: " + ("text/plain" if name == "SHA256SUMS" else "application/gzip")], headers
    owner = release(path.split("/")[7])
    if any(a["name"] == name for a in owner["assets"]):
        sys.exit("gh: Validation Failed (HTTP 422) already_exists")
    answer = {"name": name, "state": "uploaded", "size": len(data)}
    if state.get("digests", True):
        answer["digest"] = "sha256:" + hashlib.sha256(data).hexdigest()
    owner["assets"].append(dict(answer))
else:
    sys.exit("gh: Not Found (HTTP 404) %s %s" % (method, endpoint))
seen = sum(1 for line in (here / "calls").read_text().splitlines() if line.split("\t")[0] == kind)
with open(here / "calls", "a") as calls:
    calls.write("%s\t%s %s\n" % (kind, method, endpoint))
fault = state.get("fault") or {}
do = fault.get("do") if fault.get("on") == kind and fault.get("nth", 1) == seen + 1 else None
if do == "exit": sys.exit("gh: Server Error (HTTP 502)")
if do == "hang": signal.pause()
if do == "short": owner["assets"][-1]["size"] = 1
if do == "starter": owner["assets"][-1]["state"] = "starter"
if do == "digest": owner["assets"][-1]["digest"] = "sha256:" + "0" * 64
if do == "lost": owner["assets"].pop()
if do == "answer-short": answer = dict(answer, size=1)
if do == "answer-starter": answer = dict(answer, state="starter")
if do == "answer-digest": answer = dict(answer, digest="sha256:" + "0" * 64)
if do == "vanish": answer = []
if do == "published": answer = dict(answer, draft=False)
if do == "flipped": answer = dict(answer, prerelease=not answer["prerelease"])
(here / "state.json").write_text(json.dumps(state))
text = json.dumps(answer)
sys.stdout.write({"empty": "", "truncated": text[: len(text) // 2], "error": '{"message": "Bad credentials"}',
                  "scalar": "[1]", "null": "null"}.get(do, text))
'''

# A stand-in server speaking just enough SMTP and HTTP for the smoke, with one
# planned defect, so the smoke itself is shown to refuse.
FAKE_SERVER = r'''
import http.server, json, os, signal, socketserver, sys, threading
defect = "DEFECT"
if sys.argv[1:] == ["--version"]:
    print("swarmail 9.8.7"); sys.exit(0)
listeners = {"SWARMAIL_SMTP_LISTEN", "SWARMAIL_POP3_LISTEN", "SWARMAIL_HTTP_LISTEN"}
leaked = {name for name in os.environ if name.startswith("SWARMAIL_")} - listeners
leaked |= {"GH_TOKEN", "http_proxy", "PATH", "HOME"} & set(os.environ)
if leaked or os.listdir("."):
    sys.exit("inherited %s, found %s" % (sorted(leaked), os.listdir(".")))
if defect == "dies":
    sys.exit("cannot start")
mails, reads, polls, noops = [], [], [], []
class Smtp(socketserver.StreamRequestHandler):
    def handle(self):
        def say(text): self.wfile.write(text.encode() + b"\r\n")
        say("220 stand-in")
        for line in self.rfile:
            verb = line.split()[0].upper()
            if verb == b"EHLO": say("250-stand-in\r\n250 AUTH PLAIN")
            elif verb == b"AUTH": say("235 ok")
            elif verb == b"QUIT": say("221 bye"); return
            elif verb == b"NOOP":
                noops.append(1)
                say("451 later" if defect == "noop451" or (defect == "slow" and len(noops) == 1) else "250 ok")
            elif verb == b"DATA":
                say("354 go")
                for body in self.rfile:
                    if body == b".\r\n": break
                    if body.startswith(b"Subject: "): mails.append(body[9:].decode().strip())
                say("451 later" if defect == "refuses" else "250 stored")
            else: say("250 ok")
class Http(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        status, body = 200, b"ok"
        if self.path == "/healthz":
            polls.append(1)
            if defect == "healthz503" or (defect == "slow" and len(polls) == 1): status = 503
        else:
            reads.append(1)
            seen = [] if defect == "loses" or (defect == "late" and len(reads) == 1) else mails
            body = json.dumps({"emails": [{"subject": s} for s in seen]}).encode()
        self.send_response(status); self.send_header("Content-Length", str(len(body))); self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args): pass
class Server(socketserver.ThreadingTCPServer):
    daemon_threads = True
servers = [Server(("127.0.0.1", 0), handler) for handler in (Smtp, Smtp, Http)]
for server in servers: threading.Thread(target=server.serve_forever, daemon=True).start()
def stop(*_):
    if defect != "stays": os._exit(3 if defect == "status" else 0)
signal.signal(signal.SIGTERM, stop)
ports = tuple(server.server_address[1] for server in servers)
line = "INFO swarmail listening smtp=127.0.0.1:%d pop3=127.0.0.1:%d http=127.0.0.1:%d" % ports
print("listening somewhere" if defect == "silent" else line, flush=True)
while True: signal.pause()
'''


def fake_elf(cpu, interpreter=False, needed=False, pie=False, load=True):
    """The smallest ELF64 the header check can judge."""
    dynamic = struct.pack("<qQ", 1, 1) * needed + struct.pack("<qQ", 5, 0) + struct.pack("<qQ", 0, 0)
    segments = [1] * load + [3] * interpreter + [2] * (needed or pie)
    data_at = 64 + 56 * len(segments)
    header = b"\x7fELF\x02\x01\x01" + bytes(9)
    header += struct.pack("<HHIQQQIHHHHHH", 3 if pie else 2, cpu, 1, 0, 64, 0, 0, 64, 56, len(segments), 0, 0, 0)
    table = b"".join(struct.pack("<IIQQQQQQ", kind, 4, data_at if kind == 2 else 0, 0, 0,
                                 len(dynamic), len(dynamic), 8) for kind in segments)
    return header + table + dynamic + b"payload " * 64


def fake_macho(cpu, dylibs=("/usr/lib/libSystem.B.dylib",), command=0x0C, kind=2):
    commands = b""
    for path in dylibs:
        text = path.encode() + b"\0"
        text += bytes(-len(text) % 8)
        commands += struct.pack("<IIIIII", command, 24 + len(text), 24, 0, 0, 0) + text
    header = b"\xcf\xfa\xed\xfe" + struct.pack("<IIIIIII", cpu, 0, kind, len(dylibs), len(commands), 0, 0)
    return header + commands + b"payload " * 64


def fake_binary(target):
    spec = TARGETS[target]
    return fake_elf(spec.cpu, pie=True) if spec.format == "elf" else fake_macho(spec.cpu)


def refused(needle, action, *args, **kwargs):
    try:
        action(*args, **kwargs)
    except Refusal as error:
        assert needle in str(error), "refused for another reason: %s (wanted %r)" % (error, needle)
        return str(error)
    raise AssertionError("not refused (wanted %r)" % needle)


class Selftest:
    def __init__(self, scratch, root, binary, version="9.8.7"):
        self.scratch, self.root, self.binary = pathlib.Path(scratch), pathlib.Path(root), binary
        self.version, self.tag = version, "v" + version
        self.tag_env = {"GITHUB_REF": "refs/tags/" + self.tag, "GITHUB_REF_NAME": self.tag}
        self.counter = 0
        # A repository of its own, so no arm depends on the checkout's state.
        self.fixture = self.directory("fixture")
        (self.fixture / "Cargo.toml").write_text(
            '[workspace]\nmembers = []\n[package]\nname = "swarmail"\nversion = "%s"\n'
            '[dependencies]\nx = { version = "1" }\n' % version)
        for name in DOC_FILES:
            (self.fixture / name).write_text(name + " text\n" * 40)
        (self.fixture / "docs/releases").mkdir(parents=True)
        (self.fixture / "docs/releases" / (self.tag + ".md")).write_text("# %s: notes\n" % self.tag)
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        who = ["-c", "user.name=selftest", "-c", "user.email=selftest@invalid", "-c", "commit.gpgsign=false"]
        for words in (["init", "-q"], ["add", "."], [*who, "commit", "-qm", "fixture"]):
            subprocess.run(["git", "-C", str(self.fixture), *words], env=env, check=True)
        self.head = checkout_head(self.fixture)
        self.smoked = self.directory("smoked")
        for target in TARGETS:
            self.add(self.smoked, target, fake_binary(target))

    def directory(self, name):
        self.counter += 1
        path = self.scratch / ("%s-%d" % (name, self.counter))
        path.mkdir()
        return path

    def built(self, data):
        path = self.directory("binary") / "swarmail"
        path.write_bytes(data)
        return path

    def add(self, directory, target, binary, receipt=True):
        """Package a stand-in and, as only a passing smoke does, its receipt."""
        path = package(self.built(binary), target, directory, self.fixture)
        if receipt:
            receipt_path(path).write_text(sha256(path.read_bytes()) + "\n")
        return path

    def script(self, name, body):
        path = self.directory("standin") / name
        path.write_text("#!%s -IS\n%s" % (sys.executable, body))
        path.chmod(0o755)
        return path

    # -- version, tag, archive --

    def case_check_tag(self):
        assert cargo_version(self.fixture) == "9.8.7"
        assert check_tag("9.8.7", self.tag_env) == "v9.8.7"
        for ref, name in (("refs/tags/v9.8.8", "v9.8.8"), ("refs/tags/9.8.7", "9.8.7"),
                          ("refs/tags/v9.8.7-rc.1", "v9.8.7-rc.1"), ("refs/heads/v9.8.7", "v9.8.7"),
                          ("refs/heads/main", "main"), ("", "")):
            refused("GITHUB_REF ", check_tag, "9.8.7", {"GITHUB_REF": ref, "GITHUB_REF_NAME": name})
        refused("GITHUB_REF None", check_tag, "9.8.7", {})
        refused("GITHUB_REF_NAME", check_tag, "9.8.7", {"GITHUB_REF": "refs/tags/v9.8.7", "GITHUB_REF_NAME": "main"})
        for text in ('[package]\nname = "x"\n', '[package]\nversion = "a/b"\n', '[dependencies]\nversion = "1.0.0"\n'):
            root = self.directory("manifest")
            (root / "Cargo.toml").write_text(text)
            refused("no single usable version", cargo_version, root)

    def case_package(self):
        for target in TARGETS:
            binary, out = fake_binary(target), self.directory("out")
            path = self.add(out, target, binary, receipt=False)
            assert path.name == "swarmail-9.8.7-%s.tar.gz" % target
            digest, size, inner = open_archive(path, target, self.fixture)
            assert (digest, size, inner) == (sha256(path.read_bytes()), path.stat().st_size, binary)
            again = self.add(self.directory("out"), target, binary, receipt=False)
            assert again.read_bytes() == path.read_bytes(), "the same inputs gave different bytes"
            assert path.read_bytes()[4:8] == bytes(4), "the gzip header carries a time"
            refused("already exists", self.add, out, target, binary)
            # An ordinary tar unpacks it, with the binary executable.
            subprocess.run(["tar", "-xzf", str(path), "-C", str(out)], check=True)
            top = out / path.name[: -len(".tar.gz")]
            assert sorted(os.listdir(top)) == sorted(("swarmail",) + DOC_FILES)
            assert os.access(top / "swarmail", os.X_OK) and not os.access(top / "NOTICE", os.X_OK)
        refused("unknown target", self.add, self.directory("out"), "riscv64-unknown-linux-musl", b"x")
        refused("is empty", self.add, self.directory("out"), "x86_64-apple-darwin", b"")
        link = self.directory("link") / "swarmail"
        link.symlink_to(sys.executable)
        refused("not a regular file", package, link, "x86_64-apple-darwin", self.directory("out"), self.fixture)
        bare = self.directory("bare")
        for name in ("Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE", "README.md"):
            shutil.copy(self.fixture / name, bare)
        refused("NOTICE is unreadable", package, self.built(b"x"), "x86_64-apple-darwin", self.directory("out"), bare)

    def case_corrupted_archive(self):
        target = "x86_64-unknown-linux-musl"

        def damaged(data, needle):
            path = self.directory("corrupt") / archive_name("9.8.7", target)
            path.write_bytes(bytes(data))
            refused(needle, open_archive, path, target, self.fixture)

        whole = self.add(self.directory("out"), target, os.urandom(4096), receipt=False).read_bytes()
        for offset in (-6, -2):  # the CRC, the length
            data = bytearray(whole)
            data[offset] ^= 1
            damaged(data, "is corrupted")
        for data in (whole[:-8], whole[: len(whole) * 3 // 4], whole + b"junk", b"PK" + whole[2:]):
            damaged(data, "is corrupted")
        damaged(b"", "")
        # One flipped bit inside the binary, in a stored block: deflate and
        # tar both read it happily, and only the CRC sees it.
        raw, packed = gzip.decompress(whole), io.BytesIO()
        with gzip.GzipFile(filename="", mode="wb", fileobj=packed, mtime=0, compresslevel=0) as out:
            out.write(raw)
        stored = bytearray(packed.getvalue())
        stored[stored.index(raw[1536:1600]) + 9] ^= 4
        damaged(stored, "CRC")

    def case_archive_layout(self):
        target, regular = "x86_64-unknown-linux-musl", tarfile.REGTYPE
        top = "swarmail-9.8.7-" + target

        def tampered(change):
            entries = [(top, tarfile.DIRTYPE, 0o755, b"", ""), (top + "/swarmail", regular, 0o755, b"b", "")]
            entries += [(top + "/" + n, regular, 0o644, (self.fixture / n).read_bytes(), "") for n in DOC_FILES]
            change(entries)
            raw = io.BytesIO()
            with tarfile.open(fileobj=raw, mode="w:gz") as tar:
                for name, kind, mode, data, link in entries:
                    member = tarfile.TarInfo(name)
                    member.type, member.mode, member.size, member.linkname = kind, mode, len(data), link
                    tar.addfile(member, io.BytesIO(data))
            path = self.directory("tampered") / archive_name("9.8.7", target)
            path.write_bytes(raw.getvalue())
            return path

        good = tampered(lambda entries: None)
        open_archive(good, target, self.fixture)
        refused("is not named", open_archive, good, "aarch64-unknown-linux-musl", self.fixture)

        def extra(name):
            return lambda entries: entries.append((name, regular, 0o644, b"x", ""))

        def binary(kind, mode, data, link=""):
            return lambda entries: entries.__setitem__(1, (top + "/swarmail", kind, mode, data, link))

        for change in (
            lambda entries: entries.pop(4),  # NOTICE
            lambda entries: entries.append(entries[1]),
            extra(top + "/extra"), extra(top + "/._swarmail"), extra(top + "/../escape"), extra("/etc/escape"),
            binary(tarfile.SYMTYPE, 0o755, b"", "/bin/sh"), binary(tarfile.LNKTYPE, 0o755, b"", top + "/NOTICE"),
            binary(regular, 0o644, b"b"), binary(regular, 0o4755, b"b"),
            lambda entries: entries.__setitem__(slice(None), [(n.replace(top, "x"), *rest) for n, *rest in entries]),
        ):
            refused("not exactly", open_archive, tampered(change), target, self.fixture)
        stale = tampered(lambda entries: entries.__setitem__(4, (top + "/NOTICE", regular, 0o644, b"stale", "")))
        refused("NOTICE differs", open_archive, stale, target, self.fixture)

    def case_binary_headers(self):
        intel, arm, mac = "x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl", "x86_64-apple-darwin"
        for target in TARGETS:
            check_headers(fake_binary(target), target)
            for other in set(TARGETS) - {target}:
                needle = "wrong architecture" if TARGETS[other].format == TARGETS[target].format else "not a 64-bit"
                refused(needle, check_headers, fake_binary(target), other)
        check_headers(fake_elf(62), intel)
        refused("PT_INTERP", check_headers, fake_elf(62, interpreter=True), intel)
        refused("DT_NEEDED", check_headers, fake_elf(183, needed=True), arm)
        refused("PT_LOAD", check_headers, fake_elf(62, load=False), intel)
        refused("truncated", check_headers, fake_elf(62)[:80], intel)
        refused("not a 64-bit", check_headers, b"#!/bin/sh\n", intel)
        cpu = TARGETS[mac].cpu
        framework = "/System/Library/Frameworks/Security.framework/Versions/A/Security"
        check_headers(fake_macho(cpu, ("/usr/lib/libiconv.2.dylib", framework)), mac)
        for path in ("/opt/homebrew/lib/libssl.dylib", "@rpath/libx.dylib", "/usr/lib/../local/lib/x.dylib"):
            for command in (0x0C, 0x80000018, 0x8000001F, 0x20, 0x80000023):
                refused("not a system library", check_headers, fake_macho(cpu, (path,), command), mac)
        refused("not an executable", check_headers, fake_macho(cpu, kind=6), mac)
        refused("truncated", check_headers, fake_macho(cpu)[:40], mac)

    # -- smoke --

    def server(self, defect=""):
        return self.script("swarmail", FAKE_SERVER.replace("DEFECT", defect))

    def case_live_smoke(self):
        server = self.server
        live_smoke(server(), "9.8.7")
        refused("--version answered", live_smoke, server(), "9.8.8")
        for defect, needle in (("dies", "no startup line"), ("refuses", "DATA answered 451"),
                               ("loses", "first read after the 250"), ("late", "first read after the 250"),
                               ("status", "status 3, not 0")):
            refused(needle, live_smoke, server(defect), "9.8.7")
        refused("no startup line", live_smoke, server("silent"), "9.8.7", start_deadline=1)
        refused("still running", live_smoke, server("stays"), "9.8.7", stop_deadline=1)

    @staticmethod
    def bounded(seconds, action, *args, **kwargs):
        """Run `action`, and fail when it is not over in time: a wait that lost
        its deadline must fail its case, not hang it. The alarm raises an
        AssertionError because the readiness poll retries on an OSError."""
        def expired(*_):
            raise AssertionError("still going after %d s: the deadline did not hold" % seconds)

        before = signal.signal(signal.SIGALRM, expired)
        signal.setitimer(signal.ITIMER_REAL, seconds)
        try:
            return action(*args, **kwargs)
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, before)

    def case_live_smoke_readiness(self):
        # Not ready twice, once for each condition, and then ready.
        live_smoke(self.server("slow"), "9.8.7")
        # Never ready, once for each condition. The deadline also covers the
        # stand-in's own start, so it leaves a loaded host room for that.
        for defect, seen in (("healthz503", "/healthz answered 503"), ("noop451", "NOOP was not answered 250")):
            self.bounded(60, refused, "not ready within the deadline: " + seen,
                         live_smoke, self.server(defect), "9.8.7", start_deadline=10)

    def case_live_smoke_environment(self):
        # The stand-in refuses a SWARMAIL_ name nobody listed ...
        name = "SWARMAIL_LEAK_PROBE"
        done = subprocess.run([str(self.server()), "serve"], env={name: "1"}, cwd=str(self.directory("empty")),
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
        assert done.returncode == 1 and ("inherited ['%s']" % name) in done.stdout.decode(), done
        # ... so a smoke that passes while the parent holds it leaked nothing.
        assert name not in os.environ
        os.environ[name] = "1"
        try:
            live_smoke(self.server(), "9.8.7")
        finally:
            del os.environ[name]

    def case_smoke_receipt_is_earned(self):
        def attempt(needle, target, binary):
            path = self.add(self.directory("smoke"), target, binary, receipt=False)
            refused(needle, smoke, path, target, self.fixture)
            assert not receipt_path(path).exists(), "a refused smoke left a receipt"

        native = [target for target, spec in TARGETS.items()
                  if spec.system == platform.system() and platform.machine() in spec.machines]
        for target in TARGETS:
            # Right headers, but nothing that runs: a foreign host refuses it
            # before running it, its own host refuses it by running it.
            attempt("" if target in native else "natively", target, fake_binary(target))
        attempt("PT_INTERP", "x86_64-unknown-linux-musl", fake_elf(62, interpreter=True))
        attempt("wrong architecture", "x86_64-unknown-linux-musl", fake_elf(183))
        path = self.add(self.directory("smoke"), "x86_64-apple-darwin", b"x")
        refused("already exists", smoke, path, "x86_64-apple-darwin", self.fixture)
        # A pass writes the receipt, and a failure after the server ran does
        # not. The stand-in is a script, so its header check alone is set
        # aside; every other step is the real one.
        if not native:
            return "no archive runs on this host"
        real = globals()["check_headers"]
        globals()["check_headers"] = lambda data, target: None
        try:
            attempt("first read after the 250", native[0], self.server("loses").read_bytes())
            path = self.add(self.directory("smoke"), native[0], self.server().read_bytes(), receipt=False)
            smoke(path, native[0], self.fixture)
        finally:
            globals()["check_headers"] = real
        assert receipt_path(path).read_text() == sha256(path.read_bytes()) + "\n"

    def case_live_candidate(self):
        if self.binary is None:
            return "skipped: no --binary"
        version = cargo_version(self.root)
        live_smoke(self.binary, version)
        refused("--version answered", live_smoke, self.binary, version + "-other")
        return "real server on loopback"

    # -- attach --

    def release(self, **state):
        """A stand-in GitHub in `state`, as the path of its `gh`."""
        gh = self.script("gh", FAKE_GH)
        state = {"commit": self.head, "tag": self.tag, "releases": [], **state}
        (gh.parent / "state.json").write_text(json.dumps(state))
        for record in ("calls", "started"):
            (gh.parent / record).write_text("")
        return gh

    def attach(self, gh, directory=None, env=None, timeout=API_TIMEOUT):
        return attach(directory or self.smoked, self.fixture, env or self.tag_env, GitHub("o/r", gh, timeout))

    @staticmethod
    def calls(gh, *kinds):
        lines = [line.split("\t") for line in (gh.parent / "calls").read_text().splitlines()]
        return [call for kind, call in lines if not kinds or kind in kinds]

    def uploaded(self, gh):
        return [call.split("name=")[1] for call in self.calls(gh, "upload")]

    def names(self):
        return sorted(archive_name(self.version, target) for target in TARGETS)

    @staticmethod
    def started(gh):
        return (gh.parent / "started").read_text().splitlines()

    @staticmethod
    def on_github(gh):
        """The first release the stand-in holds, as it holds it."""
        return json.loads((gh.parent / "state.json").read_text())["releases"][0]

    def case_smoked_set(self):
        assets = smoked_set(self.smoked, self.fixture)
        assert [asset.path.name for asset in assets] == self.names()
        intel, arm = (archive_name("9.8.7", t) for t in ("x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"))

        def put(directory, name, data):
            (directory / name).write_bytes(data)
            (directory / (name + ".sha256")).write_text(sha256(data) + "\n")

        def swap(directory):
            one, other = (directory / intel).read_bytes(), (directory / arm).read_bytes()
            put(directory, intel, other)
            put(directory, arm, one)

        def corrupt(directory):
            data = bytearray((directory / intel).read_bytes())
            data[-6] ^= 1
            put(directory, intel, bytes(data))

        def rebuild(directory, binary):
            (directory / intel).unlink()
            return self.add(directory, "x86_64-unknown-linux-musl", binary, receipt=False)

        for needle, change in (
            ("missing ['%s']" % intel, lambda d: (d / intel).unlink()),
            ("missing ['%s.sha256']" % arm, lambda d: (d / (arm + ".sha256")).unlink()),
            ("unexpected ['extra.tar.gz']", lambda d: (d / "extra.tar.gz").write_bytes(b"x")),
            ("not exactly", swap),
            ("is corrupted", corrupt),
            ("wrong architecture", lambda d: rebuild(d, fake_elf(183))),
            ("not the archive its receipt", lambda d: rebuild(d, fake_elf(62))),
            ("not the archive its receipt", lambda d: (d / (intel + ".sha256")).write_text("\n")),
        ):
            directory = self.directory("set") / "files"
            shutil.copytree(self.smoked, directory)
            change(directory)
            gh = self.release()
            refused(needle, self.attach, gh, directory)
            assert not self.calls(gh), "GitHub was asked about an unproved set"

    def case_attach_creates_a_draft(self):
        gh = self.release()
        done, names = self.attach(gh)
        assert done == "created a draft" and self.uploaded(gh) == names == self.names() + [SUMS]
        assert len(self.calls(gh, "create")) == 1
        made = self.on_github(gh)
        assert made["request"] == {"tag_name": "v9.8.7", "target_commitish": self.head, "name": "v9.8.7",
                                   "body": "# v9.8.7: notes\n", "draft": True, "prerelease": False}, made
        text = sums_text(smoked_set(self.smoked, self.fixture))
        assert made["assets"][-1]["digest"] == "sha256:" + sha256(text.encode())
        # The release list may lag behind the draft.
        assert self.attach(self.release(fault={"on": "list", "do": "vanish", "nth": 2}))[0] == "created a draft"

    def case_attach_marks_a_prerelease(self):
        candidate = Selftest(self.directory("prerelease"), self.root, None, "9.8.7-rc.1")
        for suite, prerelease in ((self, False), (candidate, True)):
            gh = suite.release()
            done, names = suite.attach(gh)
            assert done == "created a draft" and names == suite.names() + [SUMS]
            request = suite.on_github(gh)["request"]
            assert request["tag_name"] == suite.tag and request["prerelease"] is prerelease, request
            # An answer that says otherwise is refused before any file goes up.
            gh = suite.release(fault={"on": "create", "do": "flipped"})
            refused("has prerelease %s, not %s" % (not prerelease, prerelease), suite.attach, gh)
            assert not suite.uploaded(gh), suite.calls(gh)
        # A release that exists keeps the flag its author gave it.
        ours = {"id": 5, "tag_name": candidate.tag, "draft": False, "prerelease": False, "assets": []}
        gh = candidate.release(releases=[ours])
        assert candidate.attach(gh)[0] == "added to the existing release" and not candidate.calls(gh, "create")
        assert candidate.on_github(gh)["prerelease"] is False

    def case_attach_adds_to_a_release(self):
        other = {"name": "hand-made.txt", "state": "uploaded", "size": 1}
        # 150 newer releases: the tag's own is looked for on every page.
        newer = [{"id": 1000 + n, "tag_name": "v10.%d.0" % n, "draft": False, "assets": []} for n in range(150)]
        for draft in (True, False):
            ours = {"id": 5, "tag_name": "v9.8.7", "draft": draft, "assets": [other]}
            gh = self.release(releases=newer + [ours], digests=False)
            done, names = self.attach(gh)
            assert done == "added to the existing release" and self.uploaded(gh) == names == self.names() + [SUMS]
            assert not self.calls(gh, "create")
            assert all("/releases/5/" in call for call in self.calls(gh, "upload"))

    def refuses_unwritten(self, needle, env=None, timeout=API_TIMEOUT, **state):
        gh = self.release(**state)
        refused(needle, self.attach, gh, env=env, timeout=timeout)
        assert not self.calls(gh, "create", "upload"), self.calls(gh)

    def case_attach_refuses_before_writing(self):
        ours = {"id": 5, "tag_name": "v9.8.7", "draft": False, "assets": []}
        self.refuses_unwritten("GITHUB_REF", env={"GITHUB_REF": "refs/tags/v9.8.8", "GITHUB_REF_NAME": "v9.8.8"})
        self.refuses_unwritten("were built from", commit="0" * 40)
        self.refuses_unwritten("has 2 releases", releases=[ours, dict(ours, id=6, draft=True)])
        for name in self.names() + [SUMS]:
            taken = dict(ours, assets=[{"name": name, "state": "starter", "size": 0}])
            self.refuses_unwritten("already has " + name, releases=[taken])

    def case_attach_refuses_unreadable_answers(self):
        ours = {"id": 5, "tag_name": "v9.8.7", "draft": False, "assets": []}
        for on in ("commit", "list", "assets"):
            for do, needle in (("exit", "gh exited 1"), ("empty", "not JSON"), ("truncated", "not JSON"),
                               ("null", "not a JSON"),
                               ("error", "'sha' is None" if on == "commit" else "not a JSON list")):
                self.refuses_unwritten(needle, releases=[ours], fault={"on": on, "do": do})
        self.refuses_unwritten("not an object", releases=[ours], fault={"on": "list", "do": "scalar"})
        self.refuses_unwritten("no answer within the timeout", timeout=1, fault={"on": "commit", "do": "hang"})
        refused("gh did not run", self.attach, self.scratch / "no-such-gh")
        for repo in ("o/r/../x", "o", "/r", "o/", "o/...", ".../r"):
            refused("not an owner/name", GitHub, repo)

    def case_attach_failure_leaves_no_checksums(self):
        for needle, uploads, state in (
            ("gh exited 1", 0, {"fault": {"on": "create", "do": "exit"}}),
            ("not a draft", 0, {"fault": {"on": "create", "do": "published"}}),
            ("not only 77", 0, {"rival": True}),
            ("gh exited 1", 1, {"fault": {"on": "upload", "do": "exit"}}),
            ("not JSON", 2, {"fault": {"on": "upload", "do": "truncated", "nth": 2}}),
            ("gh exited 1", 3, {"fault": {"on": "upload", "do": "exit", "nth": 3}}),
            ("with 1 bytes", 4, {"fault": {"on": "upload", "do": "short", "nth": 2}}),
            ("'starter'", 4, {"fault": {"on": "upload", "do": "starter", "nth": 4}}),
            ("GitHub's digest", 4, {"fault": {"on": "upload", "do": "digest", "nth": 4}}),
            ("holds 0 assets", 4, {"fault": {"on": "assets", "do": "vanish"}}),
            # The third list is the one before SHA256SUMS.
            ("gh exited 1", 4, {"fault": {"on": "list", "do": "exit", "nth": 3}}),
            ("not only 77", 4, {"fault": {"on": "list", "do": "vanish", "nth": 3}}),
        ):
            gh = self.release(**state)
            self.says_how_to_recover(refused(needle, self.attach, gh))
            assert SUMS not in self.uploaded(gh) and len(self.uploaded(gh)) == uploads, self.calls(gh)

    @staticmethod
    def says_how_to_recover(message):
        for words in ("may now be incomplete. Even if it has a SHA256SUMS, its files must not be used until this "
                      "job is green or you have cleaned up",
                      "First check that no other run for this tag is still running or already green"):
            assert words in message, message

    def case_attach_checks_the_checksum_file(self):
        # The fifth upload is SHA256SUMS. Its own answer and the read-back
        # after it are two checks; each meets here what the other cannot see.
        # `stored` is what the release is left with: often a SHA256SUMS, which
        # is why the documents do not take one for proof of a complete set.
        for on, nth, do, needle, stored in (
            # What the upload answers, while the stored file is whole.
            ("upload", 5, "answer-short", "holds SHA256SUMS as 'uploaded' with 1 bytes", True),
            ("upload", 5, "answer-starter", "holds SHA256SUMS as 'starter'", True),
            ("upload", 5, "answer-digest", "GitHub's digest of SHA256SUMS", True),
            ("upload", 5, "truncated", "not JSON", True),
            ("upload", 5, "empty", "not JSON", True),
            ("upload", 5, "error", "'name' is None", True),
            ("upload", 5, "exit", "gh exited 1", False),
            # What is stored, behind a clean answer.
            ("upload", 5, "short", "holds SHA256SUMS as 'uploaded' with 1 bytes", True),
            ("upload", 5, "starter", "holds SHA256SUMS as 'starter'", True),
            ("upload", 5, "digest", "GitHub's digest of SHA256SUMS", True),
            ("upload", 5, "lost", "holds 0 assets named SHA256SUMS", False),
            # The second listing of the files is the read-back after it.
            ("assets", 2, "exit", "gh exited 1", True),
            ("assets", 2, "truncated", "not JSON", True),
        ):
            gh = self.release(fault={"on": on, "nth": nth, "do": do})
            self.says_how_to_recover(refused(needle, self.attach, gh))
            assert self.uploaded(gh) == self.names() + [SUMS], self.calls(gh)
            assert (SUMS in [asset["name"] for asset in self.on_github(gh)["assets"]]) is stored, do

    # -- the outside --

    def case_command_line(self):
        def run(*words, env=None):
            keep = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR") if key in os.environ}
            command = [sys.executable, str(pathlib.Path(__file__).resolve()), *map(str, words)]
            done = subprocess.run(command + ["--repo-root", str(self.fixture)], env={**keep, **(env or {})},
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            return done.returncode, done.stdout.decode()

        assert run("check-tag", env=self.tag_env)[0] == 0
        code, text = run("check-tag", env={**self.tag_env, "GITHUB_REF": "refs/heads/main"})
        assert code == 1 and "release-binaries: refusing: GITHUB_REF" in text, text
        target, out = "x86_64-unknown-linux-musl", self.directory("out") / "new"
        source = self.built(fake_elf(62, interpreter=True))
        assert run("package", "--binary", source, "--target", target, "--out-dir", out)[0] == 0
        code, text = run("smoke", "--archive", out / archive_name("9.8.7", target), "--target", target)
        assert code == 1 and "not static" in text and len(os.listdir(out)) == 1, text
        gh = self.release()
        env = {**self.tag_env, "PATH": str(gh.parent) + os.pathsep + os.environ["PATH"]}
        code, text = run("attach", "--dir", self.smoked, "--repo", "o/r", env=env)
        assert code == 0 and self.uploaded(gh)[-1] == SUMS and "created a draft" in text, text
        code, text = run("attach", "--dir", self.smoked, "--repo", "o/r", env=env)
        assert code == 1 and "nothing is overwritten" in text and len(self.uploaded(gh)) == 5, text

        def attach_to(repo):
            gh = self.release()
            env["PATH"] = str(gh.parent) + os.pathsep + os.environ["PATH"]
            return run("attach", "--dir", self.smoked, "--repo", repo, env=env), self.started(gh)

        # A --repo that would leave repos/{owner}/{name} never reaches gh.
        for repo in ("../r", "o/..", "./.", "../.."):
            (code, text), started = attach_to(repo)
            assert not started, "%s reached gh: %s" % (repo, started)
            assert code == 1 and "is not an owner/name repository" in text, text
        # An ordinary name with a dot does. The stand-in does not know that
        # repository, so this also shows that it records what it refuses.
        for repo in ("o.1/r.2", "o/.github"):
            (code, text), started = attach_to(repo)
            assert code == 1 and "HTTP 404" in text and len(started) == 1, (text, started)
            assert json.loads(started[0])[-1] == "repos/%s/commits/v9.8.7" % repo, started

    def case_documented_verification(self):
        ran = []
        for tool, command in VERIFY_COMMANDS.items():
            if shutil.which(tool) is None or (tool == "sha256sum" and platform.system() != "Linux"):
                continue
            download = self.directory("download")
            name = archive_name("9.8.7", "x86_64-unknown-linux-musl")
            (download / SUMS).write_text(sums_text(smoked_set(self.smoked, self.fixture)))

            def verify():
                return subprocess.run(["bash", "-c", command], cwd=str(download), env={**os.environ, "archive": name},
                                      stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

            assert verify().returncode != 0, "%s passes with nothing downloaded" % tool
            shutil.copy(self.smoked / name, download)
            done = verify()
            assert done.returncode == 0 and (name + ": OK") in done.stdout.decode(), done.stdout
            with open(download / name, "ab") as handle:
                handle.write(b"x")
            assert verify().returncode != 0, "%s passes a changed archive" % tool
            ran.append(tool)
        assert ("shasum" if platform.system() == "Darwin" else "sha256sum") in ran, "the host's own command did not run"
        return ", ".join(ran)


def selftest(root, binary):
    failures = 0
    names = [name for name in vars(Selftest) if name.startswith("case_")]
    with tempfile.TemporaryDirectory(prefix="release-binaries-selftest-") as scratch:
        suite = Selftest(scratch, root, binary)
        for name in names:
            shown = name[len("case_"):].replace("_", " ")
            try:
                note = getattr(suite, name)()
                print("ok    %s%s" % (shown, " (%s)" % note if note else ""), flush=True)
            except Exception as error:  # every case is reported, then the run fails
                failures += 1
                print("FAIL  %s: %s: %s" % (shown, type(error).__name__, error), flush=True)
    if failures:
        raise Refusal("selftest: %d of %d cases failed" % (failures, len(names)))
    print("release-binaries selftest: OK, %d cases" % len(names))


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    commands = parser.add_subparsers(dest="command", required=True)

    def command(name, *options):
        sub = commands.add_parser(name)
        for option in options:
            sub.add_argument(option, required=True)
        sub.add_argument("--repo-root", type=pathlib.Path, default=ROOT)
        return sub

    command("check-tag")
    command("package", "--binary", "--target", "--out-dir")
    command("smoke", "--archive", "--target")
    command("attach", "--dir", "--repo")
    command("selftest").add_argument("--binary", help="also run the live smoke against this candidate")
    args = parser.parse_args(argv)
    root = args.repo_root.resolve()
    try:
        if args.command == "check-tag":
            print("the ref is %s" % check_tag(cargo_version(root), os.environ))
        elif args.command == "package":
            print("packaged %s" % package(args.binary, args.target, args.out_dir, root))
        elif args.command == "smoke":
            print("smoked %s: sha256 %s" % (args.archive, smoke(args.archive, args.target, root)))
        elif args.command == "attach":
            done, names = attach(args.dir, root, os.environ, GitHub(args.repo))
            print("%s: %s" % (done, ", ".join(names)))
        else:
            selftest(root, args.binary)
    except Refusal as error:
        print("release-binaries: refusing: %s" % error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
