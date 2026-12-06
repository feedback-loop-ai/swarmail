# Staged for issue #433: what the pinned Alkemio executable's own bytes say about retention

The dispatcher made these files on its host on 2026-12-06. They answer the
three things issue #432's record left missing for the alkemio-mailslurper
`retention_cap` cell, each bound to the pinned executable and not to the
source files the image carries beside it:

1. its complete flag registration,
2. how it decodes `config.json`: every option it recognizes, and the default
   of each one left out,
3. whether startup, ingest, storage or background work deletes mail with no
   request.

This directory is a staging area. The delivery run decides the cell, moves
each file it cites under `docs/evals/sources/alkemio-mailslurper/` with a
lock v5 document entry, and removes the rest with the directory.

## The bytes inspected

| File | sha256 | Lock v5 field |
|---|---|---|
| `{landing}/compare-bins/2026-11-07-alkemio-mailslurper/root/mailslurper` | `1c7556f3fd8da6fb6d2f5a66a1cff258c805407028aeb9eda0a2656f46db6379` | the pin's `artifact.executable_sha256` |
| `{landing}/v4-361-bins/musl/lib/ld-musl-x86_64.so.1` | `0273b5344fc0b9f687b95ec987ecea9c2be7ef01bf8c111fb99117bc0e2e91a3` | the pin's checked runtime member |

`{landing}` stands for a directory on the dispatcher host. `binaries.sha256`
and `restart/binaries.sha256` hold the same two lines as `sha256sum` printed
them.

## Three kinds of file

**A host inspection of the executable's bytes** (`inspection/`). Nothing was
executed. The inputs were two dumps of the executable and the executable
itself:

```sh
objdump -d --no-show-raw-insn -M intel -j .text mailslurper > dis.txt
readelf -sW mailslurper > symtab.txt
python3 -I inspect-binary.py mailslurper dis.txt symtab.txt inspection
```

`tool-versions.txt` names the three tools. `inspect-binary.py` is the whole
procedure: it reads the ELF sections, the symbol table, the disassembly and
the Go runtime's own type data (names, structure fields and their tags,
interface method tables), and writes the eighteen text files. The same
executable and the same tool versions give the same files. The two dumps are
not staged (57 MB and 2 MB); they are reproducible from the executable.

"Own functions" in these files are the 378 functions of package `main` and
of every package under `github.com/mailslurper/mailslurper/`. That is the
same set `alkemio-binary-functions.txt` lists.

**An observation of the executable's usage text** (`usage/`).
`usage-procedure.sh` ran `<loader> <executable> -h` in an empty working
directory. Nothing listens and no file is read before the flags are parsed.
The usage line names the executable by its host path; that prefix is replaced
by `{landing}`. No other byte is changed.

**An observation of a restart** (`restart/`). `restart-procedure.sh` started
the executable on a fresh SQLite store with the config lock v5 declares,
delivered two messages, stopped it with SIGTERM, started it again on the same
config and the same store file, and recorded what the store held each time.
Ports and the scratch path are replaced by placeholders. The replies carry
server-chosen `Date` headers, so they record that one run and are not
reproducible bytes.

## The files

| File | What it holds |
|---|---|
| `usage/usage-stderr.txt`, `usage-stdout.txt`, `usage-exit.txt`, `working-directory-after.txt` | what `-h` printed, its exit status, and the (empty) directory it ran in |
| `inspection/go-version.txt` | the toolchain string the executable holds |
| `inspection/packages.txt` | every package that has a function in the executable, with its function count |
| `inspection/flag-registrations.txt` | every call into package `flag` from outside it, and the string constants `main.init` loads |
| `inspection/environment-reads.txt` | every call that reads the environment |
| `inspection/config-loader-calls.txt` | every caller of the configuration loader, and every decoder and file-opening call an own function makes |
| `inspection/config-loader-disassembly.txt` | `main.setupConfig`, `LoadConfigurationFromFile` and `LoadConfiguration`, whole, with strings and runtime types named |
| `inspection/config-struct-runtime-type.txt` | the structure the loader allocates and hands to the decoder: every field, its type, offset and tag |
| `inspection/own-interface-tables.txt` | every method table of an interface the own packages declare, slot by slot; the three storages' `IStorage` tables among them |
| `inspection/delete-callers.txt` | every direct call to `DeleteMailsAfterDate`, every own-function site that calls that table slot, and every reference to the `DeleteMail` handler |
| `inspection/struct-layouts.txt` | the layouts of the structures those sites take their tables from |
| `inspection/own-sql-strings.txt` | the SQL text the own functions load |
| `inspection/removal-text.txt` | every `DELETE FROM`, `DROP TABLE` or `TRUNCATE` in any loaded section that is not code, with the functions that load it |
| `inspection/sqlite-delete-disassembly.txt` | `(*SQLiteStorage).DeleteMailsAfterDate`, whole |
| `inspection/storage-startup-disassembly.txt` | `main.setupDatabase`, `ConnectToStorage`, `(*SQLiteStorage).Connect` and `(*SQLiteStorage).Create`, whole |
| `inspection/file-removal-calls.txt` | every call an own function makes that removes, truncates or replaces a file |
| `inspection/background-work.txt` | every goroutine an own function starts and every timer it sets |
| `inspection/receiver-disassembly.txt` | the mail receiver's `Receive`, whole |
| `inspection/c-library-imports.txt` | the C library functions the executable imports that read the environment or remove or cut a file |
| `restart/01` to `10`, `config.rendered.json` | the restart observation, step by step |

## What the bytes show (the dispatcher's readings: claims to check, not decisions)

### 1. Flags

- `-h` printed two flags and exited 2: `-logformat` (default `simple`) and
  `-loglevel` (default `info`). Go's `flag` package prints every flag
  registered in the default set, so this is that set, whole.
- Outside package `flag`, three calls enter it: `main.init` calls
  `flag.String` twice, and `main.main` calls `Parse`. The strings
  `main.init` loads are the two names, the two defaults and the two usage
  texts `-h` printed.
- `packages.txt` holds no other command-line package. The only package whose
  name holds "flag" is Go's own.
- No own function reads the environment. The 22 reads in the executable are
  in Go's standard library (time zone, name resolution, certificate roots,
  proxy and debug settings, the temporary directory), in logrus (whether to
  colour its output) and in `os/exec` (looking up a program).

### 2. Configuration

- `main.setupConfig` is the only caller of `LoadConfigurationFromFile`, and
  the string it passes is `config.json`. `main.main` is its only caller.
- `LoadConfigurationFromFile` opens that file and calls `LoadConfiguration`,
  whose only caller it is.
- `LoadConfiguration` allocates one `mailslurper.Configuration`, reads the
  whole file, and calls `encoding/json.Unmarshal` with a
  `*mailslurper.Configuration`. It stores nothing in the structure before or
  after the decode. So a key left out leaves its field at Go's zero value.
- The structure has 25 fields. 24 carry a JSON key (`wwwAddress`, `wwwPort`,
  `serviceAddress`, `servicePort`, `smtpAddress`, `smtpPort`, `dbEngine`,
  `dbHost`, `dbPort`, `dbDatabase`, `dbUserName`, `dbPassword`, `maxWorkers`,
  `autoStartBrowser`, `certFile`, `keyFile`, `adminCertFile`, `adminKeyFile`,
  `theme`, `authSecret`, `authSalt`, `authenticationScheme`,
  `authTimeoutInMinutes`, `credentials`). `StorageType` is tagged `json:"-"`,
  so the file cannot set it. None is a count or age limit on stored mail.
  This agrees with `alkemio-binary-types.txt`, which read the same structure
  from the DWARF data.
- The other two decoder calls in own functions are not configuration:
  `SaveConfiguration` encodes, and `GetServerVersionFromMaster` decodes a
  version check's reply. `LoadConfigurationFromFile` is the only own function
  that opens a file by name, apart from the embedded web assets' reader.

### 3. What deletes mail

- `DeleteMailsAfterDate` is slot 2 (offset `0x28`) of all three storages'
  `IStorage` tables. Nothing calls any of the three directly.
- Seven sites in own functions call slot `0x28` of some interface table. One
  is an `IStorage`:
  - `(*ServiceController).DeleteMail` takes the table from offset `0x28` of
    its receiver. `struct-layouts.txt` gives that field as
    `Database mailslurper.IStorage`. The call follows
    `PruneCode.ConvertToDate`.
  - `(*ServiceController).Login` takes it from offset `0x38`: `JWTService`.
  - `(*SMTPReader).Read` takes it from offset `0` of its receiver:
    `Connection net.Conn`.
  - `(*SMTPWorker).Work.func1` takes it from a conversion to `net.Error`.
  - `(*ConnectionManager).isConnectionClosed` takes it from its interface
    argument and passes a zero-length slice. `DeleteMailsAfterDate` takes a
    string.
  - `(*AdminController).PerformLogin` and `Logout` take it from offset `0x28`
    of an object held in a local, and pass five words with an
    `http.ResponseWriter` table among them. The controller's own offset
    `0x28` is `DebugMode`, a bool. `sessions.Session` has
    `store sessions.Store` there.
- The `DeleteMail` handler is referenced from one place:
  `main.setupServicesListener` loads its method-value wrapper, which is how a
  route is registered. So the removal runs when a request reaches that route.
- The only removal statements in Go code are the two the three
  `DeleteMailsAfterDate` functions load (`DELETE FROM attachment …` and
  `DELETE FROM mailitem WHERE 1=1`, with a date condition appended when a
  date is given). Every other `DELETE FROM`, `DROP TABLE` and `TRUNCATE` in
  the executable is inside the SQLite library's own code (its full-text,
  r-tree and schema bookkeeping) or is a journal-mode name.
- Own functions hold nine `go` statements: the connection manager's loop, an
  SMTP worker and its reader, the listener's two dispatch loops, the two HTTP
  listeners, the browser opener, and one with no fixed function. That one, in
  `(*SMTPListener).Dispatch.func1`, starts slot 0 of each element of the
  listener's `receivers` (`[]IMailItemReceiver`, offset `0xa8`). The only
  `IMailItemReceiver` table is `DatabaseReceiver`'s, and its `Receive` calls
  slot `0x58` of its `database` (`StoreMail`), never slot `0x28`.
- Own functions set two timers: one while waiting for a free worker, one
  before opening the browser. No ticker.
- So none of the functions that run without a request holds a slot-`0x28`
  call on an `IStorage`.

### 4. A fact the inspection found: the SQLite store does not survive a restart

- `(*SQLiteStorage).Create` calls `os.Stat` on the store file. If the file
  exists it calls `os.Remove` on it, and then creates both tables
  (`storage-startup-disassembly.txt`; `file-removal-calls.txt` lists the
  call, and the only other one is `SaveConfiguration` writing the config).
  `ConnectToStorage` calls the storage's slots `0x18` and `0x20` (`Connect`,
  then `Create`), and `main.setupDatabase` calls it once at startup.
- The restart observation agrees: the store held 2 messages before the stop
  and 0 after the second start, on the same config and the same file path.
  The file's digest differs between the two runs.
- This is a removal at startup, not a cap: nothing bounds the store while the
  process runs. Every measured chunk starts the target on a fresh scratch
  directory, so the collection does not depend on it. It is staged because
  the missing-evidence list asked whether startup deletes mail, and the
  honest answer is that it removes the whole SQLite file.

## Limits of this evidence

- The slot scan sees indirect calls made by loading the slot into a register
  (or calling it from memory) inside the 378 own functions. It does not see a
  call made through reflection. No symbol in the executable is a method-value
  or method-expression wrapper for `DeleteMailsAfterDate`.
- `own-sql-strings.txt` finds a string when the code states its length as an
  immediate within four instructions after loading its address.
  `removal-text.txt` does not depend on that: it searches the bytes.
- `environment-reads.txt` lists Go calls. The executable also imports the C
  library's `getenv`, `unlink`, `rmdir` and `ftruncate`
  (`c-library-imports.txt`); the linked SQLite library is the C code in it.
  What SQLite does with its own journal and temporary files is not traced
  here.
- The inspection covers the SQLite storage in depth, because that is what the
  lock's launch config selects. The MySQL and MSSQL storages are shown only
  as far as their tables and removal statements.
- The source build (`mailslurper-source-build`) and the official release were
  not inspected here. Their cells are not part of this issue.
