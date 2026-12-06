# Captures of 2026-12-06 for the two Alkemio cells and the MailSlurper raw-source ruling

Gathered by the dispatcher for story E (#351), after #431 left two Alkemio cells `not_inspected` and opened the operator's ruling on MailSlurper's inherited `raw_source`. Nothing here is in lock v5 yet: a lock entry is added only for a file a cell cites.

## What was run

Both observations ran on the dispatcher host on 2026-12-06, on loopback only, with `observation-procedure.sh` (the copy here has the host's directory replaced by `{landing}`). Each started one pinned executable in a fresh directory, with the `config.json` lock v5 declares for that target and a fresh SQLite store, then sent the requests below in file order and stopped the process with SIGTERM.

| Target | Executable sha256 | Loader |
|---|---|---|
| alkemio-mailslurper | `1c7556f3fd8da6fb6d2f5a66a1cff258c805407028aeb9eda0a2656f46db6379` (lock v5's `executable_sha256`) | `lib/ld-musl-x86_64.so.1`, sha256 `0273b5344fc0b9f687b95ec987ecea9c2be7ef01bf8c111fb99117bc0e2e91a3` (lock v5's checked member) |
| mailslurper-source-build | `eb6cd97d114f881e6a6f7170ddbe1fe914d8f52f025839631e441807f2a458ff` (lock v5's pin) | the host's |

Each `NN-*.txt` step file holds the `curl -sS -i` command line and the complete reply, status line and headers included. Only three substitutions were made to any file: the output directory became `{out}`, and the three listener ports became `{ui_port}`, `{http_port}` and `{smtp_port}`. Message ids and `Date` headers are as the server sent them, so they differ between runs.

The steps: `01` version; `02` `GET /pruneoptions`; `03` the listing of the fresh store; `04` the three SMTP deliveries, octets as sent (two to `alice@observe.test`, one to `bob@observe.test`, each with an `X-Observe` header); `05` `GET /mailcount`; `06` the complete listing; `07` `GET /mail/{id}`; `08` `GET /mail/{id}/message`; `09` `GET /mail/{id}/messageraw` (`07`–`09` for the message `observe-a1`); `10` `DELETE /mail` with `{"pruneCode":"all"}`; `11` `GET /mailcount`; `12` the complete listing; `13` the server's exit status.

## What the binary files are

`alkemio-mailslurper/binary/` is read from the pinned executable itself, which is a Go 1.13.15 binary with its symbol table and DWARF data (GNU readelf 2.46):

- `binary-types.txt`: for each of `Configuration`, `DeleteMailRequest` and `PruneOption` in `github.com/mailslurper/mailslurper/pkg/mailslurper`, the output of `readelf --debug-dump=info -W mailslurper | awk -v want=<type> -f extract-struct.awk`. It is the complete DWARF structure entry, every member included.
- `binary-functions.txt`: `readelf -sW mailslurper | awk '$4=="FUNC"{print $8}' | grep -E '^(main\.|github\.com/mailslurper/mailslurper/)' | LC_ALL=C sort -u`. It is every function of the program's own packages.

`alkemio-mailslurper/image/` holds three source files the image carries beside the executable: the entry point with its two flags, and the configuration and storage setup.

## Files

| File | Origin | Bytes | sha256 |
|---|---|---|---|
| `observation-procedure.sh` | the procedure both observations ran | 3133 | `ae5cc29107248d2f2645a7286b5fb13dce7723af2b8e16c7ea3771c4b3017a26` |
| `alkemio-mailslurper/observation/01-version.txt` | observation of the pinned Alkemio executable | 220 | `8672b73a51c7488a21ad8c8e4d36586497152ec397c065de7b771f27c567a13a` |
| `alkemio-mailslurper/observation/02-pruneoptions.txt` | observation of the pinned Alkemio executable | 452 | `82e2522775ad7c5ce1a4bf5862e2d786d1ae9b9e49c0e4d76de8a4dbbe40de4a` |
| `alkemio-mailslurper/observation/03-list-fresh.txt` | observation of the pinned Alkemio executable | 280 | `0250c94ad6545144fbee6221a28189dcb3ffa1fa866cbc88a216b9ea17de2308` |
| `alkemio-mailslurper/observation/04-smtp-deliveries.txt` | observation of the pinned Alkemio executable | 929 | `7262886c643e0fead6beeea85d1c6435f7133e89a6810ce3948ffc521ea208b8` |
| `alkemio-mailslurper/observation/05-mailcount-before.txt` | observation of the pinned Alkemio executable | 239 | `166fdc3cad240a13aa7b7edf78b86fbea6358786a1690379df448dd33180745f` |
| `alkemio-mailslurper/observation/06-list-before.txt` | observation of the pinned Alkemio executable | 1533 | `e2fe4bf97ffd8be28b3df9ddc0ec3ebdbea1b01182791c11b4748e70c5ae92a8` |
| `alkemio-mailslurper/observation/07-get-by-id.txt` | observation of the pinned Alkemio executable | 691 | `0160ea09866fed2e39561804a8b47d0428435ecb2db13d56bfb6ec4a353dbe0d` |
| `alkemio-mailslurper/observation/08-get-message.txt` | observation of the pinned Alkemio executable | 291 | `57c9617451b99ae0e4220900f5125cdb4cd7668b05d4501965007a31403fe2ce` |
| `alkemio-mailslurper/observation/09-get-messageraw.txt` | observation of the pinned Alkemio executable | 297 | `f74ec5d5a1276cc3e67720a5c54d481276fcad38ac54049b1dd45583fc16ffe7` |
| `alkemio-mailslurper/observation/10-delete-all.txt` | observation of the pinned Alkemio executable | 283 | `58c7410d8dac74af4ea924e9c46c6461dde7aac000f3938ffae3f01eda409344` |
| `alkemio-mailslurper/observation/11-mailcount-after.txt` | observation of the pinned Alkemio executable | 239 | `90c407dd538870b2daf8cf9374c20af3548cc941d8f92d378fbe85bc07322206` |
| `alkemio-mailslurper/observation/12-list-after.txt` | observation of the pinned Alkemio executable | 280 | `af8ee5cdd2e9de5956ea9ed965e0e4b7d854d0d8c8b71c3186caad049fdaf9f4` |
| `alkemio-mailslurper/observation/13-server-exit.txt` | observation of the pinned Alkemio executable | 14 | `9d82696477468cc703451894c7574d6c674c36cbb9832290f29c2d94f9e6126a` |
| `alkemio-mailslurper/observation/binaries.sha256` | `sha256sum` of what was started | 234 | `9e63e43f2b8a844ce24a5f94be4ba4bbe3f774a28f78f6606097b05e6597e826` |
| `alkemio-mailslurper/observation/config.rendered.json` | the configuration written for the run | 290 | `d6feed61fffb0b1e664b3a889877862bd3f04fed1bd060731b72ab20600dc037` |
| `alkemio-mailslurper/observation/server.log` | the server's stdout and stderr | 5533 | `3a9fd7196afd24c08acb46c2d495082a7c8f41a0fcccc4d630bf0a526c33a7f1` |
| `mailslurper-source-build/observation/01-version.txt` | observation of the pinned source build | 220 | `39bd1ed6a4caa02b004f2597faa2a9ef6c81f9f947310e7edcedc7bef73b8d50` |
| `mailslurper-source-build/observation/02-pruneoptions.txt` | observation of the pinned source build | 452 | `2fea6393bce092b663f54aa1a0e3f0d3e48914afdda099e808ae3c70056e7e80` |
| `mailslurper-source-build/observation/03-list-fresh.txt` | observation of the pinned source build | 280 | `af8ee5cdd2e9de5956ea9ed965e0e4b7d854d0d8c8b71c3186caad049fdaf9f4` |
| `mailslurper-source-build/observation/04-smtp-deliveries.txt` | observation of the pinned source build | 929 | `7262886c643e0fead6beeea85d1c6435f7133e89a6810ce3948ffc521ea208b8` |
| `mailslurper-source-build/observation/05-mailcount-before.txt` | observation of the pinned source build | 239 | `6c4b45658c2f33f43133b8a2c746f2c9e0611c3179ceaf16d73e1074f2fa2cc2` |
| `mailslurper-source-build/observation/06-list-before.txt` | observation of the pinned source build | 1533 | `70f5d823e19031a2d6d0a4d7936428ca3d7b204a5a7db1e874c82282fe7f6c6d` |
| `mailslurper-source-build/observation/07-get-by-id.txt` | observation of the pinned source build | 691 | `0cb17ab0d9f27bf5a5a3349638915935c3010a44b5d7f95e82f267ca5e9284b8` |
| `mailslurper-source-build/observation/08-get-message.txt` | observation of the pinned source build | 291 | `2f4fa7344be0766524b3911777c3a7ffa1a1dea9fb6ca29b01dabeb081d28f3e` |
| `mailslurper-source-build/observation/09-get-messageraw.txt` | observation of the pinned source build | 296 | `938edee5d9f3e6c3a3c210cbfbe8d1de47fd5f31d4265022b7033ca36447f42f` |
| `mailslurper-source-build/observation/10-delete-all.txt` | observation of the pinned source build | 283 | `58c7410d8dac74af4ea924e9c46c6461dde7aac000f3938ffae3f01eda409344` |
| `mailslurper-source-build/observation/11-mailcount-after.txt` | observation of the pinned source build | 239 | `90c407dd538870b2daf8cf9374c20af3548cc941d8f92d378fbe85bc07322206` |
| `mailslurper-source-build/observation/12-list-after.txt` | observation of the pinned source build | 280 | `af8ee5cdd2e9de5956ea9ed965e0e4b7d854d0d8c8b71c3186caad049fdaf9f4` |
| `mailslurper-source-build/observation/13-server-exit.txt` | observation of the pinned source build | 14 | `88f5ed6031ad4d5fc73a4630d45c7d91958ff58719ea9b5be5bb990e51594fd9` |
| `mailslurper-source-build/observation/binaries.sha256` | `sha256sum` of what was started | 115 | `b736802fd6399bfffd20e19d029cd770b09d7c1775ebea715bea79e41da944f3` |
| `mailslurper-source-build/observation/config.rendered.json` | the configuration written for the run | 288 | `b702b87855f44342f65384ce39eee9aef0e9af4717a6b9102b2bc9531484d679` |
| `mailslurper-source-build/observation/server.log` | the server's stdout and stderr | 5855 | `7aeb0670e2663db46ef7e238c9ef62bdb74592c7e846b596814242b3a39ad8a1` |
| `alkemio-mailslurper/binary/binary-types.txt` | DWARF of the pinned Alkemio executable | 8639 | `a1efda9aac37e29afdfa68f53ab3e79a047ee5c3cb92a4722b6934c2ab80c066` |
| `alkemio-mailslurper/binary/binary-functions.txt` | symbol table of the pinned Alkemio executable | 29015 | `ea4136bb9e38df3f7685c4a6583fe7f1fddf25d8af81ce919fd638b7d9aa1a33` |
| `alkemio-mailslurper/binary/extract-struct.awk` | the filter that produced `binary-types.txt` | 387 | `bed725c35378730e2b17f4ac300b6f7c9e2c10e65c6e82192684061e2351326e` |
| `alkemio-mailslurper/image/alkemio-mailslurper.go` | member of the image capture of 2026-11-07 (`ghcr.io/alkem-io/test-suites/mailslurper@sha256:55029f542c19d0fe570450dc5a30f54dbdb24d9113a6e0e1bf96da000ebd0838`, the directory holding the pinned executable), `mailslurper.go` | 2640 | `4f8b8924a73cfd1330216ce8b7df299c80f5a845ce0a2a1fa431e16e23b3432e` |
| `alkemio-mailslurper/image/alkemio-setup-config.go` | member of the image capture of 2026-11-07 (`ghcr.io/alkem-io/test-suites/mailslurper@sha256:55029f542c19d0fe570450dc5a30f54dbdb24d9113a6e0e1bf96da000ebd0838`, the directory holding the pinned executable), `setupConfig.go` | 516 | `fdbaa067ac3880f6bf8c024329f957c9e7d9a39913ff9b770803311959db7f5e` |
| `alkemio-mailslurper/image/alkemio-setup-database.go` | member of the image capture of 2026-11-07 (`ghcr.io/alkem-io/test-suites/mailslurper@sha256:55029f542c19d0fe570450dc5a30f54dbdb24d9113a6e0e1bf96da000ebd0838`, the directory holding the pinned executable), `setupDatabase.go` | 660 | `e29a43e7e3c91cb3932d1daffa81c04d7ecb9323a2d800a966a75277bfdd7aed` |

## What the bytes show, for whoever decides the cells

These are the dispatcher's readings. The cells are decided from the files, not from this list.

- **Alkemio `retention_cap`.** `binary-types.txt` lists all 25 members of the configuration structure: addresses and ports, the database settings, `MaxWorkers`, `AutoStartBrowser`, the certificate and key files, `Theme`, the authentication settings, `Credentials` and `StorageType`. None limits or expires stored mail. `alkemio-mailslurper.go` defines two flags, `logformat` and `loglevel`, and `alkemio-setup-config.go` loads `config.json` from the working directory. In `binary-functions.txt` the only functions that remove mail are the storages' `DeleteMailsAfterDate`, reached from the service controller's `DeleteMail`.
- **Alkemio native `clear`.** `02` lists four prune codes, `all` ("All emails") among them. With three mails held for two recipients (`05`, `06`), `10` answered `200` with the body `3`, and `11` and `12` show an empty store.
- **Alkemio `raw_source`.** `07` is the JSON record: its `body` is the decoded text with `<br/>` added, and it has no field holding the delivered octets (`Message` is `null`). `08` is that body. `09` answers `404`: the fork has no `messageraw` route.
- **The source build's `messageraw` route, for the operator's ruling.** `09` answers `200`, `text/html`, with `first for alice<br />line two<br />`: the decoded body only. None of the delivered header lines is in it (`04` shows them as sent, `X-Observe` included), and the line breaks are rewritten.
