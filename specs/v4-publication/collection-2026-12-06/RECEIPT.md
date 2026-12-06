# The protocol v4 collection of 2026-12-06: the dispatcher's staging receipt

Staged for the publication of story E (decision 0132 §11 to §13, part of
#351). This file records how the collection ran and what was copied into
`docs/evals/v4-2026-12-06/`. It is the record of one run on one host. It
quotes no comparison figure and is not the write-up.

## The run

| Fact | Value |
|---|---|
| Run id | `collect-v4-20261206T173114Z-2242409` |
| Command | `scripts/compare-mail.sh collect-v4`, as `docs/evals/v4-2026-12-06/reproduce.txt` gives it |
| Candidate | main `321f0445a2e3dcc3db62bedb3250be44da599396` (the freeze, #442), `candidate_dirty` false |
| Protocol | `fair-mail-comparison-v4`, frozen, sha256 `c52d5d544eecffa96a8aa9bf286ba0de47a762938f095bd6b49979053f69f504` |
| Source lock | v5, sha256 `814495a76aafdea4f4f54fd3d7b8747273661bc6f27651c2fe34b01365f4e950` |
| Driver | `mail_compare`, frozen by the wrapper, sha256 `9640de2245079f4fd26edcdf18127b1b05a41147fef98ba011ff69de95e3085f` |
| Swarmail | release binary, sha256 `2f5b47b08339970cec83c8a216e56728461615b441c3ff1bfd933f4873789325` |
| Started | 2026-12-06T19:31:14+02:00 |
| Ended | 2026-12-07T01:22:52+02:00, wrapper exit 1 |
| Chunks | 264 planned, 264 run, 264 sealed, every scope clean |
| Admission | `admit-v4 --seal`, then `admit-v4`: "sealed with 264 chunks", "admitted with 264 chunks" |

Exit 1 is the wrapper's code for "sealed, with a target's own failures": a
chunk exits 1 when any measured row is a wrong result, a failure or a
timeout. No chunk ended in an infrastructure failure, and none was run
twice.

| Chunk kind | Chunks | Exit 0 | Exit 1 | Summed wall time |
|---|---|---|---|---|
| cost | 24 | 15 | 9 | 63.9 min |
| waits | 24 | 12 | 12 | 56.8 min |
| API, native | 96 | 66 | 30 | 120.9 min |
| API, MCP | 48 | 12 | 36 | 90.2 min |
| test execution | 72 | 50 | 22 | 15.8 min |

**A second admission.** On 2026-12-07 the dispatcher ran `admit-v4` again on
the sealed directory, with the same frozen driver and the same executables,
outside the wrapper: exit 0, "admitted with 264 chunks". The eleven
artifacts `index.json` names matched their digests.

**One refused start before it.** The first start, at 19:30:55, was refused
at the wrapper's `candidate` step and launched nothing: the host's local
`main` branch was behind `origin/main`, and `collect-v4` requires the
candidate in the history of every main ref that exists. The local ref was
fast-forwarded and the run started 19 seconds later. Nothing was collected
by the refused start.

## The host during the run

The host is shared. Other sessions ran builds and test suites for the whole
run, on the measurement CPUs as well; the dispatcher could not stop them.
`chunks.json` records the load average before and after every chunk:

- 1-minute load before a chunk: lowest 3.37, median 13.41, highest 109.83;
- 113 of the 264 chunks started at a 1-minute load of 16 or more, 22 at 32
  or more.

`host.json` records the rest: 128 logical CPUs, targets on CPUs 0 and 1,
the client on CPUs 2 to 31, the frequency governor `powersave`, and the
SMT siblings of the two target CPUs (64 and 65) outside the set the run
owned. The write-up must state all of this beside its figures.

## What was copied

`docs/evals/v4-2026-12-06/` holds the files 0132 §12 names.

- **Sealed bytes, unchanged:** `manifest.json`, `report.json`,
  `report-api.json`, `report-cost.json`, `report-testexec.json`,
  `report-waits.json`, `footprint.json` and `host.json`. Each matches its
  digest in `index.json`.
- **`index.json`:** the run's completion index, unchanged.
- **Three files with the host's landing directory written as `{landing}`:**
  `chunks.json` (1,734 places), `launches.json` (114) and `reproduce.txt`
  (10). Nothing else in them is changed. Their digests in `index.json` are
  those of the sealed originals; replacing `{landing}` with the directory
  restores those bytes exactly, which the staging checked. No other path
  under a home directory occurs in any copied file.
- **`samples.sha256`:** the sha256 and byte count of every chunk's
  `samples.jsonl`, in plan order, each equal to that chunk's own index: 264
  files, 236,183,123 bytes. The raw samples stay out of git (0132 §12).
- **`published.sha256`:** the sha256 and byte count of every committed file,
  with its relation to the sealed artifact.

The whole sealed directory (chunks, ledger, every artifact) is kept on the
dispatcher host as `collect-v4-2026-12-06/`, and as one archive,
`collect-v4-2026-12-06.tar.zst`, 17,845,448 bytes, sha256
`11206d83f2ec648157c261963eba5d67e2d5af246b2751e4f807c622cd0ecfa8`.

## Not in this receipt

No figure, no ranking and no reading of the results. Those belong to the
write-up, which is derived from the committed report files.
