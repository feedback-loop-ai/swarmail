# The protocol v3 collection that could not be sealed (2026-12-06)

The dispatcher's record of one failed run, staged for #437. It is output
observed from one run on one host, not reproducible bytes. The run is
incomplete: it is not resumed, sealed by another build, admitted or
published (0091 §6). Its files stay on the dispatcher host as evidence of
the failure only, and no figure in them is a comparison result.

## The run

| Fact | Value |
|---|---|
| Run id | `collect-20261206T001512Z-3911849` |
| Mode | `collect`, through `scripts/compare-mail.sh collect` |
| Candidate | `dd8092fe4b5a691fc485401a8e1ca3bbc5bd554a`, `candidate_dirty` false |
| Protocol | `fair-mail-comparison-v3`, sha256 `229babaac849ae832ecb1a9f8ec742c970d0f36edc9d26d4ff9bb9c3c0d7224e` |
| Source lock | sha256 `ed201599dd57441cbcf0c7e66e7c82a56dd217ef683b7bf4e72ae7ce9d3a04b1` |
| Host | linux, x86_64, kernel `Linux 7.0.0-38-generic`, 32 CPUs given to the run |
| Prelaunch | `2026-12-06T00:15:12Z` |
| End | 2026-12-06, about 11 h 17 min after the wrapper started |
| Launches and cleanup receipts | 720 and 720 |
| Exit | 2 |
| `manifest.json` | 173,954 bytes, sha256 `d213a597a1e1af8521569c7044f15a91dc0a332e49c5ba2bb9c4396f1ccb5324` |
| `samples.jsonl` | 673,805,342 bytes, 1,766,969 rows, sha256 `4da2cea6ccc484042bfe8131b81373d200c40310b83cf95fb6d56e6bfeb960a0` |
| `report.json` | written (1,107,547 bytes) before the failure |
| Index | none; the run was never sealed |

The driver's last lines are in `log-tail.txt`, with the host's landing
directory written as `{landing}`.

## What the manifest planned, and what was written

The manifest lists 1152 planned entries. 816 of them state a row count,
1,018,896 rows in all. The other 336 are the `visible` phase, whose row
count the manifest gives as `null`: it is not known before the launch.

| Phase | Planned entries | Planned rows | Rows written | Bytes written | Mean bytes per row | Longest row, bytes |
|---|---|---|---|---|---|---|
| send | 336 | 1,008,000 | 1,008,000 | 398,279,078 | 395.1 | 426 |
| visible | 336 | not stated | 748,073 | 271,277,359 | 362.6 | 381 |
| verified | 336 | 336 | 336 | 126,042 | 375.1 | 405 |
| present | 48 | 4,800 | 4,800 | 1,889,302 | 393.6 | 408 |
| future | 48 | 4,800 | 4,800 | 1,884,621 | 392.6 | 407 |
| empty | 48 | 960 | 960 | 348,940 | 363.5 | 377 |
| all | 1152 | 1,018,896 stated | 1,766,969 | 673,805,342 | 381.3 | 426 |

Row lengths include the newline. The rows of this run all had a null
`reason`; a row that carries a reason text is longer than any row counted
here, so the longest row above is an observation, not a bound.

## What it does not show

- That any other run has this size. The `visible` rows depend on what each
  target made visible.
- The size of the index of a sealed run of this size, or of any `report.json`
  other than this run's.
- Anything about protocol v4, which seals each chunk on its own.
