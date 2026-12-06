#!/usr/bin/env python3
"""Read facts out of a Go 1.13 amd64 ELF executable's own bytes.

usage: python3 -I inspect-binary.py EXECUTABLE DISASSEMBLY SYMTAB OUTDIR

  EXECUTABLE   the executable
  DISASSEMBLY  objdump -d --no-show-raw-insn -M intel -j .text EXECUTABLE
  SYMTAB       readelf -sW EXECUTABLE

It writes text files into OUTDIR. Nothing is executed and nothing but the three
inputs is read. "Own" functions are those of package main and of every package
under OWN_PREFIX.
"""
import bisect
import collections
import re
import struct
import sys

OWN_PREFIX = "github.com/mailslurper/mailslurper/"
PKG = OWN_PREFIX + "pkg/mailslurper."


def own(name):
    return name.startswith("main.") or name.startswith(OWN_PREFIX)


class Elf:
    def __init__(self, path):
        self.b = open(path, "rb").read()
        b = self.b
        assert b[:4] == b"\x7fELF" and b[4] == 2 and b[5] == 1, "ELF64 little-endian"
        shoff = struct.unpack_from("<Q", b, 0x28)[0]
        shentsize, shnum, shstrndx = struct.unpack_from("<HHH", b, 0x3A)
        raw = []
        for i in range(shnum):
            name, typ, flags, addr, off, size = struct.unpack_from(
                "<IIQQQQ", b, shoff + i * shentsize
            )
            raw.append((name, typ, flags, addr, off, size))
        stroff = raw[shstrndx][4]
        self.sections = {}
        self.loaded = []
        for name, typ, flags, addr, off, size in raw:
            end = b.index(b"\0", stroff + name)
            n = b[stroff + name : end].decode()
            self.sections[n] = (addr, off, size, typ)
            if addr and typ != 8:  # allocated, not NOBITS
                self.loaded.append((addr, off, size, n))
        self.loaded.sort()

    def section_of(self, va):
        for addr, off, size, n in self.loaded:
            if addr <= va < addr + size:
                return n
        return None

    def read(self, va, n):
        for addr, off, size, _ in self.loaded:
            if addr <= va and va + n <= addr + size:
                return self.b[off + va - addr : off + va - addr + n]
        return None

    def u64(self, va):
        d = self.read(va, 8)
        return None if d is None else struct.unpack("<Q", d)[0]

    def i32(self, va):
        d = self.read(va, 4)
        return None if d is None else struct.unpack("<i", d)[0]


def load_symtab(path):
    by_name, funcs = {}, {}
    for line in open(path, encoding="utf-8", errors="replace"):
        p = line.split(None, 7)
        if len(p) < 8 or not p[0].rstrip(":").isdigit():
            continue
        try:
            addr = int(p[1], 16)
        except ValueError:
            continue
        name = p[7].rstrip("\n")
        by_name[name] = (addr, int(p[2], 0), p[3])
        if p[3] == "FUNC":
            funcs[addr] = name
    return by_name, funcs


HEAD = re.compile(r"^([0-9a-f]{16}) <(.+)>:$")
INSN = re.compile(r"^\s*([0-9a-f]+):\t(.*)$")
CALL = re.compile(r"^call\s+([0-9a-f]+) <(.+?)(?:\+0x[0-9a-f]+)?>$")
LEA = re.compile(r"^lea\s+(\w+),\[rip\+0x[0-9a-f]+\]\s+# ([0-9a-f]+)")
RIPMOV = re.compile(r"\[rip\+0x[0-9a-f]+\]\s+# ([0-9a-f]+) <(.+?)>")
IMMQ = re.compile(r"^mov\s+QWORD PTR \[[^\]]+\],0x([0-9a-f]+)$")
IMMR = re.compile(r"^mov\s+e?[a-z0-9]+,0x([0-9a-f]+)$")


def load_disassembly(path):
    """An ordered {function: [(address, text)]}."""
    out, cur = collections.OrderedDict(), None
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        m = HEAD.match(line)
        if m:
            cur = out.setdefault(m.group(2), [])
            continue
        m = INSN.match(line)
        if m and cur is not None:
            cur.append((int(m.group(1), 16), m.group(2).strip()))
    return out


# ---- Go 1.13 runtime type data -------------------------------------------

KINDS = {
    1: "bool", 2: "int", 3: "int8", 4: "int16", 5: "int32", 6: "int64",
    7: "uint", 8: "uint8", 9: "uint16", 10: "uint32", 11: "uint64",
    12: "uintptr", 13: "float32", 14: "float64", 15: "complex64",
    16: "complex128", 17: "array", 18: "chan", 19: "func", 20: "interface",
    21: "map", 22: "ptr", 23: "slice", 24: "string", 25: "struct",
    26: "unsafe.Pointer",
}


class Types:
    def __init__(self, elf, syms):
        self.elf = elf
        self.base = syms["runtime.types"][0]
        self.end = syms["runtime.etypes"][0]

    def name_at(self, va):
        """(name, tag) of a runtime `name` at va."""
        h = self.elf.read(va, 3)
        if h is None:
            return None, None
        flags, n = h[0], (h[1] << 8) | h[2]
        s = self.elf.read(va + 3, n)
        tag = None
        if flags & 2:
            t = self.elf.read(va + 3 + n, 2)
            tn = (t[0] << 8) | t[1]
            tag = self.elf.read(va + 5 + n, tn).decode("utf-8", "replace")
        return s.decode("utf-8", "replace"), tag

    def type_at(self, va):
        """A dict for the `_type` at va, or None if va holds no type."""
        if not (self.base <= va < self.end):
            return None
        d = self.elf.read(va, 48)
        if d is None:
            return None
        size, ptrdata, hsh, tflag, align, falign, kind, alg, gc, stro, ptt = struct.unpack(
            "<QQIBBBBQQii", d
        )
        k = kind & 31
        if k not in KINDS or not (0 < stro < self.end - self.base) or align not in (1, 2, 4, 8, 16):
            return None
        name, _ = self.name_at(self.base + stro)
        if name is None or not name or not name.isprintable():
            return None
        if tflag & 2:  # tflagExtraStar
            name = name[1:]
        return {"va": va, "size": size, "kind": KINDS[k], "name": name}

    def struct_fields(self, va):
        ptr, n = self.elf.u64(va + 56), self.elf.u64(va + 64)
        out = []
        for i in range(n):
            f = ptr + 24 * i
            nm, tag = self.name_at(self.elf.u64(f))
            t = self.type_at(self.elf.u64(f + 8))
            off = self.elf.u64(f + 16)
            out.append((nm, t["name"] if t else "?", off >> 1, bool(off & 1), tag))
        return out

    def elem(self, va):
        return self.elf.u64(va + 48)


def go_string(elf, va, n):
    d = elf.read(va, n)
    if d is None:
        return None
    try:
        s = d.decode("utf-8")
    except UnicodeDecodeError:
        return None
    return s if all(c.isprintable() or c in "\n\t\r" for c in s) else None


def show(s):
    return s.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t").replace("\r", "\\r")


def string_refs(elf, insns):
    """Go string constants a function loads: a rip-relative lea into .rodata
    whose length the code states as an immediate within the next four
    instructions. Yields (address of the lea, string address, text)."""
    for i, (a, t) in enumerate(insns):
        m = LEA.match(t)
        if not m:
            continue
        va = int(m.group(2), 16)
        if elf.section_of(va) != ".rodata":
            continue
        for _, t2 in insns[i + 1 : i + 5]:
            m2 = IMMQ.match(t2) or IMMR.match(t2)
            if not m2:
                continue
            n = int(m2.group(1), 16)
            if 0 < n <= 4096:
                s = go_string(elf, va, n)
                if s is not None:
                    yield a, va, s
                    break


def main():
    exe, dis_path, sym_path, outdir = sys.argv[1:5]
    elf = Elf(exe)
    syms, funcs = load_symtab(sym_path)
    dis = load_disassembly(dis_path)
    types = Types(elf, syms)
    own_fns = [f for f in dis if own(f)]

    def w(name, lines):
        with open(f"{outdir}/{name}", "w", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n")

    def calls_to(pred, callers=None):
        out = []
        for f, insns in dis.items():
            if callers is not None and not callers(f):
                continue
            for a, t in insns:
                m = CALL.match(t)
                if m and pred(m.group(2)):
                    out.append((f, a, m.group(2)))
        return out

    def listing(fn):
        out = [f"{syms[fn][0]:016x} <{fn}>: {syms[fn][1]} bytes"]
        strs = {a: (va, s) for a, va, s in string_refs(elf, dis[fn])}
        for a, t in dis[fn]:
            note = ""
            m = LEA.match(t)
            if a in strs:
                note = f'    ; string {len(strs[a][1])} bytes: "{show(strs[a][1])}"'
            elif m:
                ty = types.type_at(int(m.group(2), 16))
                if ty:
                    note = f"    ; runtime type: {ty['kind']} {ty['name']}"
            out.append(f"  {a:x}:\t{t}{note}")
        return out

    # 1. Every package with a function in the executable.
    pkgs = collections.Counter()
    for a, name in funcs.items():
        if "." not in name or re.search(r"\.(isra|part|constprop|cold|lto_priv)\b", name):
            pkgs["(C and assembly symbols without a Go package)"] += 1
            continue
        m = re.match(r"^((?:[^/]*/)*[^.(]*)\.", name)
        pkgs[m.group(1) if m else name] += 1
    w("packages.txt", [f"{n:6d}  {p}" for p, n in sorted(pkgs.items())])

    # 2. Flag registration and environment reads.
    reg = calls_to(lambda s: s.startswith("flag."), lambda f: not f.startswith("flag."))
    lines = ["# every call into package flag from a function outside package flag", "# caller\tcall address\tcallee"]
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in reg]
    lines += ["", "# string constants main.init loads (flag names, defaults and usage texts among them)"]
    for init in [f for f in dis if f in ("main.init", "main.init.0", "main.init.ializers")]:
        for a, va, s in string_refs(elf, dis[init]):
            lines.append(f'{init}\t{a:x}\t"{show(s)}"')
    w("flag-registrations.txt", lines)

    env = ("os.Getenv", "os.LookupEnv", "os.Environ", "syscall.Getenv", "os.ExpandEnv")
    lines = ["# every call to " + ", ".join(env), "# caller\tcall address\tcallee"]
    got = calls_to(lambda s: s in env)
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in got]
    lines += ["", f"# of those, callers in package main or under {OWN_PREFIX}: {sum(1 for f, _, _ in got if own(f))}"]
    w("environment-reads.txt", lines)

    # 3. The configuration loader.
    lines = []
    for target in (PKG + "LoadConfigurationFromFile", PKG + "LoadConfiguration", "main.setupConfig"):
        lines.append(f"# every call to {target}")
        lines += [f"{f}\t{a:x}" for f, a, _ in calls_to(lambda s, t=target: s == t)]
        lines.append("")
    decoders = lambda s: s.startswith("encoding/json.") or s.startswith("encoding/xml.") or s.startswith("encoding/gob.")
    lines.append("# every call from an own function into encoding/json, encoding/xml or encoding/gob")
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in calls_to(decoders, own)]
    lines.append("")
    files = ("os.Open", "os.OpenFile", "os.Create", "io/ioutil.ReadFile", "io/ioutil.ReadAll", "io/ioutil.ReadDir", "os.ReadFile")
    lines.append("# every call from an own function to " + ", ".join(files))
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in calls_to(lambda s: s in files, own)]
    w("config-loader-calls.txt", lines)

    lines = []
    for fn in ("main.setupConfig", PKG + "LoadConfigurationFromFile", PKG + "LoadConfiguration"):
        lines += listing(fn) + [""]
    w("config-loader-disassembly.txt", lines)

    # The structure LoadConfiguration allocates and hands to the decoder.
    seen, lines = set(), []
    for a, t in dis[PKG + "LoadConfiguration"]:
        m = LEA.match(t)
        ty = types.type_at(int(m.group(2), 16)) if m else None
        if not ty or ty["va"] in seen:
            continue
        seen.add(ty["va"])
        lines.append(f"# loaded at {a:x} in LoadConfiguration: runtime type at {ty['va']:x}: {ty['kind']} {ty['name']}, {ty['size']} bytes")
        st = ty
        if ty["kind"] == "ptr":
            st = types.type_at(types.elem(ty["va"]))
            lines.append(f"#   points to the runtime type at {st['va']:x}: {st['kind']} {st['name']}, {st['size']} bytes")
        if st["kind"] == "struct":
            lines.append("# field\ttype\toffset\tembedded\ttag")
            for nm, tn, off, emb, tag in types.struct_fields(st["va"]):
                lines.append(f"{nm}\t{tn}\t{off}\t{'yes' if emb else 'no'}\t{tag or ''}")
        lines.append("")
    w("config-struct-runtime-type.txt", lines)

    # 4. What deletes mail.
    lines = []
    slot = {}
    for name in sorted(n for n in syms if n.startswith("go.itab.") and n.split(",")[-1].startswith(OWN_PREFIX)):
        addr, size, _ = syms[name]
        lines.append(f"# {name} at {addr:x}, {size} bytes")
        lines.append("# slot\toffset in the table\tfunction")
        for i in range((size - 24) // 8):
            fn = funcs.get(elf.u64(addr + 24 + 8 * i), "?")
            lines.append(f"{i}\t0x{24 + 8 * i:x}\t{fn}")
            if fn.endswith(".DeleteMailsAfterDate") and name.endswith("," + PKG + "IStorage"):
                slot[name] = 24 + 8 * i
        lines.append("")
    assert len(set(slot.values())) == 1, slot
    off = next(iter(slot.values()))
    w("own-interface-tables.txt", lines)

    # What the mail receivers do with a message.
    lines = []
    for fn in sorted(f for f in dis if own(f) and f.endswith(".Receive")):
        lines += listing(fn) + [""]
    w("receiver-disassembly.txt", lines)

    # The C library functions the executable imports that read the environment or remove or cut a file.
    ds_addr, ds_off, ds_size, _ = elf.sections[".dynsym"]
    st_addr, st_off, st_size, _ = elf.sections[".dynstr"]
    imports = []
    for k in range(ds_size // 24):
        n = struct.unpack_from("<I", elf.b, ds_off + 24 * k)[0]
        end = elf.b.index(b"\0", st_off + n)
        imports.append(elf.b[st_off + n : end].decode())
    watch = ("getenv", "secure_getenv", "unlink", "unlinkat", "remove", "rename", "truncate", "ftruncate", "rmdir")
    w("c-library-imports.txt", ["# of " + ", ".join(watch) + ", the ones in the executable's dynamic symbol table",
                                f"# (dynamic symbols in all: {len([i for i in imports if i])})"] + sorted(i for i in imports if i in watch))

    lines = ["# every direct call to a function named DeleteMailsAfterDate", "# caller\tcall address\tcallee"]
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in calls_to(lambda s: s.endswith("DeleteMailsAfterDate"))]
    lines += ["", f"# every own function that loads slot 0x{off:x} of an interface table and calls it",
              "# (an IStorage value's DeleteMailsAfterDate is called this way; so is the method",
              "# in the same slot of any other interface, so each site is shown with the",
              "# instructions before it)"]
    slot_load = re.compile(r"^mov\s+(\w+),QWORD PTR \[(\w+)\+0x%x\]$" % off)
    slot_call = re.compile(r"^call\s+QWORD PTR \[\w+\+0x%x\]$" % off)
    sites = []
    for f in own_fns:
        insns = dis[f]
        for i, (a, t) in enumerate(insns):
            if slot_call.match(t):
                sites.append((f, i, i))
                continue
            m = slot_load.match(t)
            if not m:
                continue
            for j in range(i + 1, min(i + 12, len(insns))):
                if re.match(r"^call\s+%s$" % m.group(1), insns[j][1]):
                    sites.append((f, i, j))
                    break
                if re.match(r"^(mov|lea)\s+%s," % m.group(1), insns[j][1]):
                    break
    for f, i, j in sites:
        lines.append("")
        lines.append(f"## {f}: slot loaded at {dis[f][i][0]:x}, called at {dis[f][j][0]:x}")
        for a, t in dis[f][max(0, i - 30) : j + 1]:
            note = ""
            m = LEA.match(t)
            ty = types.type_at(int(m.group(2), 16)) if m else None
            if ty:
                note = f"    ; runtime type: {ty['kind']} {ty['name']}"
            lines.append(f"  {a:x}:\t{t}{note}")
    lines += ["", f"# sites: {len(sites)}"]
    lines += ["", "# every symbol whose name holds DeleteMail", "# address\tsize\tkind\tname"]
    for name in sorted(n for n in syms if "DeleteMail" in n):
        lines.append(f"{syms[name][0]:x}\t{syms[name][1]}\t{syms[name][2]}\t{name}")
    handler = OWN_PREFIX + "cmd/mailslurper/controllers.(*ServiceController).DeleteMail"
    lines += ["", f"# every function that calls {handler}", "# or loads the address of it or of its method-value wrapper (-fm)", "# function\taddress\tinstruction"]
    want = {syms[n][0]: n for n in (handler, handler + "-fm") if n in syms}
    for f, insns in dis.items():
        for a, t in insns:
            m = CALL.match(t)
            m2 = LEA.match(t)
            if (m and int(m.group(1), 16) in want) or (m2 and int(m2.group(2), 16) in want):
                lines.append(f"{f}\t{a:x}\t{t}")
    w("delete-callers.txt", lines)

    # The structures those sites take their interface tables from.
    tl_addr, tl_off, tl_size, _ = elf.sections[".typelink"]
    named = {}
    for k in range(tl_size // 4):
        ty = types.type_at(types.base + elf.i32(tl_addr + 4 * k))
        if ty and ty["kind"] == "ptr":
            el = types.type_at(types.elem(ty["va"]))
            if el and el["kind"] == "struct":
                named.setdefault(el["name"], set()).add(el["va"])
    lines = ["# layouts from the executable's runtime type data (found through .typelink)"]
    for nm in ("controllers.ServiceController", "controllers.AdminController", "mailslurper.SMTPReader",
               "mailslurper.SMTPWorker", "mailslurper.ConnectionManager", "sessions.Session",
               "mailslurper.SMTPListener", "mailslurper.DatabaseReceiver"):
        for va in sorted(named.get(nm, ())):
            ty = types.type_at(va)
            lines += ["", f"# struct {nm} at {va:x}, {ty['size']} bytes", "# field\ttype\toffset (hex)\tembedded"]
            for fnm, tn, o, emb, _ in types.struct_fields(va):
                lines.append(f"{fnm}\t{tn}\t{o} (0x{o:x})\t{'yes' if emb else 'no'}")
        if nm not in named:
            lines += ["", f"# struct {nm}: not found through .typelink"]
    w("struct-layouts.txt", lines)

    # Files the own functions remove, truncate or replace.
    rm = ("os.Remove", "os.RemoveAll", "os.Truncate", "os.Rename", "os.Create", "io/ioutil.WriteFile", "os.(*File).Truncate")
    lines = ["# every call from an own function to " + ", ".join(rm), "# caller\tcall address\tcallee"]
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in calls_to(lambda s: s in rm, own)]
    w("file-removal-calls.txt", lines)

    # The toolchain the executable names.
    bv = syms["runtime.buildVersion"][0]
    w("go-version.txt", ["# the string runtime.buildVersion holds", go_string(elf, elf.u64(bv), elf.u64(bv + 8))])

    # 5. SQL text the own functions load.
    word = re.compile(r"\s*\)?\s*(delete|drop|truncate|update|insert|replace|create|alter|pragma|vacuum|select|with|and|where|order|limit)\b", re.I)
    lines = ["# every string constant an own function loads that starts with an SQL word",
             "# (a string is found when the code states its length as an immediate within the",
             "# four instructions after the lea; removal-text.txt searches the bytes",
             "# themselves and does not depend on that)",
             "# function\tlea address\tstring"]
    n_sql = 0
    for f in own_fns:
        for a, va, s in string_refs(elf, dis[f]):
            if word.match(s) and not f.startswith(OWN_PREFIX + "cmd/mailslurper/www."):
                lines.append(f'{f}\t{a:x}\t"{show(s)}"')
                n_sql += 1
    lines += ["", f"# strings: {n_sql}"]
    w("own-sql-strings.txt", lines)

    # 6. Every place the executable's read-only data spells a row or table removal,
    #    and the functions that load an address at or shortly before it.
    targets = collections.defaultdict(set)
    for f, insns in dis.items():
        for a, t in insns:
            m = LEA.match(t)
            if m:
                targets[int(m.group(2), 16)].add(f)
    keys = sorted(targets)
    lines = ["# every occurrence of DELETE FROM, DROP TABLE or TRUNCATE, any letter case, in every",
             "# loaded section that is not code",
             "# section\taddress\ttext from there (60 bytes)\tnearest loaded address at or before it (distance)\tfunctions loading that address"]
    code = {".text", ".plt", ".plt.got", ".init", ".fini"}
    scanned = []
    for s_addr, s_off, s_size, s_name in elf.loaded:
        if s_name in code:
            continue
        scanned.append(s_name)
        blob = elf.b[s_off : s_off + s_size]
        for m in re.finditer(rb"(?i)delete\s+from|drop\s+table|truncate\s", blob):
            va = s_addr + m.start()
            ctx = blob[m.start() : m.start() + 60].decode("latin-1")
            ctx = "".join(c if c.isprintable() else "." for c in ctx)
            k = bisect.bisect_right(keys, va) - 1
            if k >= 0 and va - keys[k] <= 512:
                near = f"{keys[k]:x} ({va - keys[k]})\t" + ", ".join(sorted(targets[keys[k]]))
            else:
                near = "none within 512 bytes\t"
            lines.append(f"{s_name}\t{va:x}\t{ctx}\t{near}")
    lines += ["", "# sections searched: " + " ".join(scanned)]
    w("removal-text.txt", lines)

    # 7. The functions that hold the removal, whole.
    lines = []
    for fn in (PKG + "(*SQLiteStorage).DeleteMailsAfterDate", PKG + "getDeleteMailQuery"):
        if fn in dis:
            lines += listing(fn) + [""]
    w("sqlite-delete-disassembly.txt", lines)

    # The storage's startup, whole.
    lines = []
    for target in (PKG + "ConnectToStorage", "main.setupDatabase"):
        lines.append(f"# every call to {target}")
        lines += [f"{f}\t{a:x}" for f, a, _ in calls_to(lambda s, t=target: s == t)]
        lines.append("")
    for fn in ("main.setupDatabase", PKG + "ConnectToStorage", PKG + "(*SQLiteStorage).Connect", PKG + "(*SQLiteStorage).Create"):
        lines += listing(fn) + [""]
    w("storage-startup-disassembly.txt", lines)

    # 8. Background work: every goroutine an own function starts, and every timer it sets.
    lines = ["# every call from an own function to runtime.newproc (a go statement)", "# caller\tcall address\tfunction started (the funcval loaded just before the call)"]
    for f in own_fns:
        insns = dis[f]
        for i, (a, t) in enumerate(insns):
            m = CALL.match(t)
            if not (m and m.group(2) == "runtime.newproc"):
                continue
            started = "?"
            for a2, t2 in reversed(insns[max(0, i - 40) : i]):
                m2 = LEA.match(t2)
                if m2:
                    va = int(m2.group(2), 16)
                    started = funcs.get(va) or funcs.get(elf.u64(va) or 0)
                    if started:
                        break
                    started = "?"
            lines.append(f"{f}\t{a:x}\t{started}")
            if started == "?":
                lines.append("#   no fixed function: the pointer is read from data. The instructions before the call:")
                lines += [f"#     {a2:x}:\t{t2}" for a2, t2 in insns[max(0, i - 24) : i + 1]]
    timers = lambda s: s in ("time.NewTicker", "time.NewTimer", "time.AfterFunc", "time.Tick", "time.After", "time.Sleep")
    lines += ["", "# every call from an own function to time.NewTicker, NewTimer, AfterFunc, Tick, After or Sleep", "# caller\tcall address\tcallee"]
    lines += [f"{f}\t{a:x}\t{s}" for f, a, s in calls_to(timers, own)]
    w("background-work.txt", lines)

    print(f"own functions: {len(own_fns)}; DeleteMailsAfterDate slot 0x{off:x}; candidate sites {len(sites)}; own SQL strings {n_sql}")


if __name__ == "__main__":
    main()
