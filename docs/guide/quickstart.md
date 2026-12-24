# Quickstart, configuration and stopping

[← README](../../README.md) · [Guide index](README.md)

One binary, three ports, no config. **Docker:**

```
docker run --rm --stop-timeout 30 -p 1025:1025 -p 1110:1110 -p 8025:8025 ghcr.io/feedback-loop-ai/swarmail:0.7.0
```

`--rm` takes the container's anonymous `/data` volume with it: the image
declares `VOLUME /data`, so a run without `--rm` leaves one volume behind
per container even after `docker rm -f`. `--stop-timeout 30` gives the
graceful drain room (see *Stopping* below).

`:0.7.0` is the v0.7.0 release. It exists once the signed `v0.7.0` tag's
release run has published it ([v0.7.0 notes](../releases/v0.7.0.md));
until then use `:main` or a checkout. A release tag publishes both
`:v<version>` and `:<version>`: the `v0.2.0` release run published
`:v0.2.0` and `:0.2.0` on 2026-11-02, the `v0.3.0` release run published
`:v0.3.0` and `:0.3.0` on 2026-11-03, the `v0.4.0` release run published
`:v0.4.0` and `:0.4.0` on 2026-11-06, and the `v0.5.0` tag (2026-11-17),
the `v0.5.1` tag (2026-12-08), the `v0.6.0` tag (2026-12-13) and the
`v0.7.0` tag publish theirs when their release runs pass (see [Kubernetes](kubernetes.md) for the
conditions). `:v0.1.0` was never published, and `:0.1.0` is the 2026-10-12
first build. v0.5.0 and every earlier release lock a JSON parser that a
crafted MCP request can crash (RUSTSEC-2026-0650); v0.5.1 and later fix it
([v0.5.1 notes](../releases/v0.5.1.md)).

**The continuous build.** `:main` is rebuilt from the main branch each
time a change lands there and CI passes. Use it when you want the newest
change and accept that the image under that tag moves; pin `:sha-<commit>`
(or build locally) when you need the same build again:

```
docker run --rm --stop-timeout 30 -p 1025:1025 -p 1110:1110 -p 8025:8025 ghcr.io/feedback-loop-ai/swarmail:main
```

**Persistence in Docker:** set `SWARMAIL_DATA_FILE` and mount a named
volume at `/data`. The image ships `/data` owned by its runtime uid 65532,
so a fresh named volume is writable (`:main` carries it, as do `:0.2.0`,
`:0.3.0`, `:0.4.0` and every later release image, `:0.7.0` included; the
2026-10-12 `:0.1.0` build predates it):

```
docker run --rm --stop-timeout 30 -p 1025:1025 -p 1110:1110 -p 8025:8025 \
  -v swarmail-data:/data -e SWARMAIL_DATA_FILE=/data/swarmail.db \
  ghcr.io/feedback-loop-ai/swarmail:0.7.0
```

The named volume outlives the container — that is the point — so remove
it yourself when the data is no longer wanted: `docker volume rm
swarmail-data`. A volume an older image created is owned by root;
`chown 65532:65532` its contents once, or start from a fresh volume.

**From source:** `cargo run -- serve` (Rust stable; everything else is
vendored), or `cargo install --locked --path .` from a checkout — the
crate is not published on crates.io.

## A ready-to-run binary

Neither Docker nor Rust is needed for this one. **Binaries start with
v0.7.0: v0.6.0 and earlier have none.** From v0.7.0 on, each release on
the [Releases page](https://github.com/feedback-loop-ai/swarmail/releases)
carries four archives and one `SHA256SUMS`:

| Your machine | Archive |
|---|---|
| Linux, x86_64 | `swarmail-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux, arm64 | `swarmail-<version>-aarch64-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `swarmail-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `swarmail-<version>-x86_64-apple-darwin.tar.gz` |

The Linux binaries are static, so they need nothing from the distribution.
Download your archive and `SHA256SUMS` into one directory. If a release has
archives but no `SHA256SUMS`, its upload has not finished: do not use its
files yet.

**Linux:** check the archive, unpack it, run the binary. Put the release's
version in place of `<version>`, here and below.

```
archive=swarmail-<version>-x86_64-unknown-linux-musl.tar.gz
sha256sum -c --ignore-missing SHA256SUMS && tar -xzf "$archive"
"${archive%.tar.gz}/swarmail" serve
```

**macOS:** the same steps. Its `shasum` cannot skip the archives you did
not download, so `grep` picks your line out first.

```
archive=swarmail-<version>-aarch64-apple-darwin.tar.gz
grep "  $archive$" SHA256SUMS | shasum -a 256 -c - && tar -xzf "$archive"
"${archive%.tar.gz}/swarmail" serve
```

Go on only if the check prints the archive's name and `OK`. It proves that
the archive arrived whole, not who built it: nothing here is signed.

**The macOS binaries are not signed or notarized.** Browsers mark what they
download as quarantined, and if the binary carries that mark, macOS refuses
to run it and says it could not verify the developer or check it for
malware. A file fetched with `curl` usually has no such mark and simply
runs. If yours is blocked, first make sure the checksum matched, then
remove the mark from that one file:

```
xattr -d com.apple.quarantine "${archive%.tar.gz}/swarmail"
```

The archive also holds both license texts, `NOTICE` and the README. Run
this way, Swarmail listens on loopback only and keeps mail in memory; the
settings are under [Configuration](#configuration).

## The first loop

This transcript is real — a stock `smtplib` delivering, the
REST surface answering:

```
$ curl -X POST localhost:8025/api/v1/inboxes/quickstart/seed \
    -H 'content-type: application/json' \
    -d '{"from":"noreply@x.io","to":"ada@x.io","subject":"Verify your account",
         "text":"Welcome! Verify at https://x.io/verify?token=abc123 — code 424242 is your fallback."}'
{"id":"01a1261e-…","inbox":"quickstart", …,
 "links":["https://x.io/verify?token=abc123"], "codes":["424242"]}      # extraction ran

$ python3 - <<'EOF'                                    # a real client, really delivered
import smtplib
s = smtplib.SMTP('localhost', 1025, timeout=10)
s.sendmail('kratos@x.io', ['ada@x.io'],
           "From: kratos@x.io\r\nTo: ada@x.io\r\nSubject: Reset your password\r\n\r\n"
           "Reset: https://x.io/reset?token=xyz789 or use 998877.")
s.quit()
EOF

$ curl "localhost:8025/api/v1/inboxes/quickstart/await?to=ada@x.io&count=1&timeout_ms=5000"
{
  "matched": 1,
  "total": 1,
  "emails": [ { "subject": "Reset your password",
                "links": ["https://x.io/reset?token=xyz789"],
                "codes": ["998877"] } ]                 # no regex over HTML — fields
}
```

`await` blocks until the mail arrives (or the timeout answers `matched: 0`)
— push-based, no polling. Fixtures without SMTP: `…/seed` runs the full
parse + extraction pipeline. Per-test isolation needs no config: the AUTH
username names the inbox.

**One SMTP connection serves one inbox.** A session's first successful
AUTH fixes its inbox; a second AUTH on the same connection answers `503`
and changes nothing (decisions 0028 and 0034). Python's `smtplib` treats that `503`
as "already authenticated" and does not raise, so `s.login('a', 'x')`
followed by `s.login('b', 'x')` on one `SMTP` object files *both* tests'
mail under `a`. Open a fresh connection per inbox (a new `smtplib.SMTP`
per test); only a successful STARTTLS resets the identity on an open
connection.

## Configuration

Environment knobs: `SWARMAIL_SMTP_LISTEN` (default `127.0.0.1:1025`),
`SWARMAIL_POP3_LISTEN` (`127.0.0.1:1110`), `SWARMAIL_HTTP_LISTEN`
(`127.0.0.1:8025` — the image and the chart set `0.0.0.0`, see the
[network posture](network-posture.md)),
`SWARMAIL_MAILSLURPER_LISTEN` (no default, off: the opt-in
[MailSlurper service API](compat-shims.md#mailslurper-service-api), a global
view of every inbox), `SWARMAIL_MAX_PER_INBOX` (`100000`, `0` = unlimited),
`SWARMAIL_URL` (the MCP stdio bridge's upstream, default
`http://127.0.0.1:8025`),
`SWARMAIL_TLS_CERT`/`SWARMAIL_TLS_KEY`,
`SWARMAIL_TLS_HANDSHAKE_TIMEOUT_MS` (`10000`), `SWARMAIL_DATA_FILE`,
`SWARMAIL_MAX_SESSIONS` (`256` concurrent sessions per SMTP and POP3
listener, at least `1`; one more is answered `421`; the flag is
`--max-sessions`. Each session holds a file descriptor, and the default is
sized so that three times the cap stays under the usual 1024 soft limit
(decision 0027 §3): above about 340, raise `ulimit -n` first),
`SWARMAIL_ROUTE_DOMAIN` (unset = off; the flag is `--route-domain`, see
[*One sending identity, many agents*](recipient-routing.md); proposed 0112).
`SWARMAIL_DNS_POLICY` (a JSON file of declared DNS TXT records for deliverability
reports; the flag is `--dns-policy`; a bad file stops startup) and
`SWARMAIL_DNS_RESOLVER` (`declared`, the default; `real` is refused, as there is no real DNS;
see [*Deliverability reports*](deliverability.md); decision 0120, accepted).
Logging: `RUST_LOG` (env-filter syntax; default
`swarmail=info,tower_http=off`). `serve` and `gen-cert` log to stdout —
`gen-cert` also prints its `wrote <cert> and <key>` line there — and
write a refusal (`swarmail: <reason>`, exit 1) to stderr. Only `mcp`
logs to stderr, because its stdout is the JSON-RPC protocol and nothing
else (decision 0029 §4).

**Stopping:** `SIGTERM` (Docker's default stop signal, and the image's
declared `STOPSIGNAL`) or `SIGINT` starts the graceful drain, which may
take up to its **10 s** deadline (decision 0027 §7). A bare `docker stop`
also waits only 10 s before `SIGKILL`, so its grace meets the drain only
at the knife's edge (0027 §8): a kill that lands there turns the drain's
tail into crash recovery — every mail already answered `250` is
committed, anything not yet answered is refused, so the loss is grace,
never correctness. Give it room: run with `--stop-timeout 30` as above,
or stop with `docker stop -t 30`. Kubernetes' default 30 s grace already
clears the drain. A second signal during the drain exits 70 at once.
