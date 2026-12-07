# The protocol v3 collection of 2026-12-07: the dispatcher's staging receipt

Staged for the publication #349 still owes: the nine-target protocol v3
comparison, collected, admitted and published. This file records how the
collection ran and what was copied into `docs/evals/v3-2026-12-07/`. It is
the record of one run on one host. It quotes no comparison figure and is not
the write-up.

## The run

| Fact | Value |
|---|---|
| Run id | `collect-20261206T233031Z-1907890` |
| Command | `scripts/compare-mail.sh collect`, as `docs/evals/v3-2026-12-07/reproduce.txt` gives it |
| Candidate | main `7cb9fdd9210e373b64815e1b3511688e27142d23` (#485, the artifact bound of #437), `candidate_dirty` false |
| Protocol | `fair-mail-comparison-v3`, from its history bytes `docs/evals/history/2026-11-07-protocol.v3.json`, sha256 `229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e` |
| Source lock | v4, from `docs/evals/history/2026-11-07-sources.lock.v4.json`, sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1` |
| Documents | `--documents docs/evals`, the route 0132 §1.4 and the freeze record give for protocol v3 |
| Driver | `mail_compare`, built by the wrapper at the candidate, sha256 `66fa17f4c39ec5256268f3c1508f818824c639f1b7645d24b3145489f724ac99` |
| Swarmail | release binary built by the wrapper at the candidate, sha256 `2f5b47b08339970cec83c8a216e56728461615b441c3ff1bfd933f4873789325` |
| Host | linux, x86_64, kernel `Linux 7.0.0-38-generic`, 32 CPUs given to the run |
| Started | 2026-12-07T01:28:53+02:00 (the wrapper); prelaunch `2026-12-06T23:30:31Z` |
| Ended | 2026-12-07T12:25:58+02:00, wrapper exit 1, about 10 h 57 min |
| Launches and cleanup receipts | 720 and 720; every cleanup reaped, its group gone, its listeners closed and its scratch removed; none forced |
| Seal | sealed; `index.json` names `manifest.json`, `report.json` and `samples.jsonl` |
| Admission | the wrapper's `admit`: "admitted with 1772571 rows" |

Exit 1 is the wrapper's code for "sealed and admitted, with a target's own
failures" (`docs/evals/README.md`). The driver printed 214 workload-failure
lines before the seal; each is a measured row of the report, in the
throughput, stress and wait profiles. No launch ended in an infrastructure
failure, and the run was not resumed.

**A second admission.** On 2026-12-07, after the run, the dispatcher ran
`mail_compare admit` on the sealed directory against the protocol v3 history
bytes, with the same driver executable, outside the wrapper: exit 0,
"admitted with 1772571 rows". The three artifacts `index.json` names matched
their digests.

**Two negative checks**, same executable, same directory:

- against the active protocol (`docs/evals/protocol.json`, protocol v4):
  refused, exit 2, "a protocol 4 run is admitted by admit-v4, chunk by chunk
  and as one run";
- against protocol v2 (`docs/evals/history/2026-10-30-protocol.v2.json`):
  refused, exit 2, "the manifest names a different protocol".

**The attempt before it.** Protocol v3's first full collection, run
`collect-20261206T001512Z-3911849`, could not be sealed: its samples were
larger than the driver's artifact bound as it then was. Its record is
`specs/artifact-bound/failed-run-2026-12-06/RECEIPT.md`, and the change that
followed is #437. This run is a new collection at main with that change. It
reuses nothing from the failed run.

## What the manifest planned, and what was written

The manifest lists 1152 planned entries. 816 of them state a row count,
1,018,896 rows in all. The other 336 are the `visible` phase, whose row
count is not known before the launch.

| Phase | Planned entries | Planned rows | Rows written | Bytes written | Mean bytes per row | Longest row, bytes |
|---|---|---|---|---|---|---|
| send | 336 | 1,008,000 | 1,008,000 | 398,213,775 | 395.1 | 426 |
| visible | 336 | not stated | 753,675 | 273,329,080 | 362.7 | 381 |
| verified | 336 | 336 | 336 | 126,061 | 375.2 | 405 |
| present | 48 | 4,800 | 4,800 | 1,888,904 | 393.5 | 408 |
| future | 48 | 4,800 | 4,800 | 1,884,907 | 392.7 | 407 |
| empty | 48 | 960 | 960 | 348,940 | 363.5 | 377 |
| all | 1152 | 1,018,896 stated | 1,772,571 | 675,791,667 | 381.2 | 426 |

Row lengths include the newline. 56,679 rows carry a `reason`. The samples
are 675,791,667 bytes, under the driver's artifact bound of 1,536 MiB
(1,610,612,736 bytes).

## The host during the run

The host is shared, and protocol v3 enforces no resource budget
(`resource_profile` is `unenforced_local`).

- The collection ran pinned to CPUs 0 to 31 of 128 logical CPUs. The SMT
  siblings of those CPUs (64 to 95) were outside the set the run was given.
- The frequency governor read `powersave` when checked after the run; it was
  not recorded during it.
- The load average was 28.71, 22.53, 18.70 (1, 5 and 15 minutes) when the
  wrapper started, and 56.22, 34.50, 23.23 when it ended. **Nothing recorded
  the load in between.** The report has no load per launch, unlike protocol
  v4's chunk ledger.
- For the whole run the dispatcher's own delivery runs and merge gates ran
  on the same host, pinned to CPUs 32 to 63 and 96 to 127. Other sessions'
  work on the host was not under the dispatcher's control and was not
  pinned away from the measurement CPUs.

The write-up must state all of this beside its figures.

## What was copied

`docs/evals/v3-2026-12-07/` holds:

- **Sealed bytes, unchanged:** `manifest.json`. It matches its digest in
  `index.json`.
- **`index.json`:** the run's completion index, unchanged.
- **`report.json`, with the host's landing directory written as
  `{landing}`** in 270 places: the process paths of two targets' runtimes in
  `launches[].members` (GreenMail's Java runtime, 180; the Alkemio image's
  loader, 90). Nothing else in it is changed. Its digest in `index.json` is
  that of the sealed original, 1,110,619 bytes; replacing `{landing}` with
  the directory restores those bytes exactly, which the staging checked. The
  committed file is 1,098,199 bytes.
- **`reproduce.txt`:** the command as run, with the same placeholder.
- **`samples.sha256`:** the sha256 and byte count of `samples.jsonl`, equal
  to the index's. The raw samples stay out of git.
- **`published.sha256`:** the sha256 and byte count of every committed file,
  with its relation to the sealed artifact.

No path under a home directory occurs in any copied file.

The whole sealed directory is kept on the dispatcher host as
`compare-out-v3-2026-12-07/`, and as one archive,
`compare-out-v3-2026-12-07.tar.zst`, 27,911,420 bytes, sha256
`f53c1ae597929dec04b2445078a3a67b73bdcf5cfa0cc069289c03e0f143c0a7`. The
samples read back from the archive have the index's digest.

## Not in this receipt

No figure, no ranking and no reading of the results. Those belong to the
write-up, which is derived from the committed report.
