# Host proofs before the protocol v4 freeze, 2026-12-06

Output observed on the dispatcher host on 2026-12-06. These files record one run of each proof. They are not reproducible bytes: a new run prints new process ids, timings and loads.

## What ran

- **Tree:** `bb0f40d6843c6616d4fe5af2116b18830497a68e`, the tree #433 delivers. The checkout was clean.
- **Procedure:** `docs/evals/README.md`, "What the freeze still needs", item 2. Each proof ran alone, as one process: `timeout 600 taskset -c 0-31 "$bin" --ignored --exact <proof> --test-threads=1 --nocapture`, with `/proc/loadavg` read before and after.
- **Built binaries:** `built.sha256` (the candidate `swarmail`, the optimized driver from `cargo bench --locked --no-run --bench mail_compare`, the eval binary, and the test binary). `{landing}` stands for the dispatcher's directory of worktrees and pinned binaries.
- **Competitors:** each supplied executable was compared with lock v5's `executable_sha256` before any proof ran, and all seven matched (`competitors-against-lock-v5.txt`). `runtime.sha256` holds the GreenMail jar, the JRE's `java` and the musl loader.
- **Host:** one AMD Ryzen Threadripper PRO 3995WX (64 cores, 128 threads), Linux 7.0.0-38-generic, systemd 259. CPUs 0-31 ran the proofs. The host is shared: other sessions' work ran unpinned throughout, which the load columns show.

## Results

All 22 proofs exited 0 with `test result: ok. 1 passed; 0 failed`. The complete output of each is in `logs/<proof>.log`: the load before, the proof's output, the load after, and its exit.

| Proof | Exit | Load before | Load after | Seconds | Result |
|---|---|---|---|---|---|
| `api_section::api_native_real_swarmail` | 0 | 22.09 | 20.53 | 15.37 | passed |
| `api_section::api_native_real_mailpit` | 0 | 20.53 | 24.08 | 19.56 | passed |
| `api_section::api_native_real_mailhog` | 0 | 24.08 | 22.87 | 11.37 | passed |
| `api_section::api_native_real_mailslurper_source_build` | 0 | 22.87 | 26.14 | 305.62 | passed on `fill_not_reached` |
| `api_section::api_native_real_smtp4dev` | 0 | 26.14 | 19.49 | 33.84 | passed |
| `api_section::api_native_real_inbucket` | 0 | 19.49 | 17.56 | 11.80 | passed |
| `api_section::api_native_real_greenmail` | 0 | 17.56 | 12.21 | 54.56 | passed |
| `api_section::api_native_real_alkemio_mailslurper` | 0 | 12.21 | 12.44 | 17.25 | passed |
| `api_section::api_fill_100k_real` | 0 | 12.44 | 10.95 | 40.39 | passed |
| `api_section::api_mcp_real_swarmail` | 0 | 10.95 | 9.48 | 41.40 | passed |
| `api_section::api_mcp_bridge_real_mailpit` | 0 | 9.48 | 7.78 | 67.95 | passed |
| `api_section::api_mcp_bridge_real_mailhog` | 0 | 7.78 | 7.91 | 70.44 | passed |
| `api_section::api_mcp_bridge_real_mailslurper_source_build` | 0 | 7.91 | 15.06 | 305.80 | passed on `fill_not_reached` |
| `api_section::testexec_real_swarmail` | 0 | 15.06 | 16.96 | 8.09 | passed |
| `api_section::testexec_real_mailpit` | 0 | 16.96 | 17.37 | 6.62 | passed |
| `api_section::testexec_real_mailpit_p32` | 0 | 17.37 | 17.01 | 7.75 | passed |
| `api_section::testexec_real_smtp4dev_p8` | 0 | 17.01 | 21.84 | 17.83 | passed |
| `api_section::testexec_real_smtp4dev_p32` | 0 | 21.84 | 25.57 | 17.75 | passed |
| `api_section::mutation_real_mailhog_delete` | 0 | 25.57 | 25.57 | 0.42 | passed |
| `api_section::mutation_real_mailhog_clear` | 0 | 25.57 | 25.57 | 0.44 | passed |
| `api_section::mutation_real_mailslurper_source_build_clear` | 0 | 25.57 | 25.57 | 0.79 | passed |
| `api_section::mutation_real_alkemio_mailslurper_clear` | 0 | 25.57 | 26.73 | 0.76 | passed |

## What two of these passes do not prove

`api_native_real_mailslurper_source_build` and `api_mcp_bridge_real_mailslurper_source_build` passed on `fill_not_reached` (0132 §6.4), the one other pass the README accepts for the source-built MailSlurper. Such a pass proves the shortfall, held exactly, and nothing of that route's operations: no cell was measured. The source build's clear was exercised by `mutation_real_mailslurper_source_build_clear`.

