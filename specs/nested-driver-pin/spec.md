# Move the nested eval driver to brokkr 0.17.0

Issue #426, part of #391. A baseline coordinator selecting a new via-brokkr product must be able to launch the release used to establish the three families' session-file shapes. A report reader must still be able to reproduce yesterday's paid measurement from its artifacts alone. These operations have different evidence requirements. The release authenticates a launch. The stored product, contract and companion authenticate a measurement.

The operator authorized this move, including the retained-read contract, in the December 5 acceptance of [0145](../../docs/decisions/0145-nested-session-locators.md), drawing on [0142](../../docs/decisions/0142-codex-pin-172.md). Record execution of that ruling in a dated addendum to 0145 at implementation. The observed finishes and file shapes come from hand launches. Each family still needs an observation that the file named by its driver lies in the same trial's private HOME under the eval wrapper. The minimum live baseline product is 30 paid trials and lacks operator approval.

## Acceptance Criteria

1. A version-2 selection for linux-x86_64 admits the following production driver identity with the family's valid flags. At launch the wrapper measures the selected executable and checks the bounded version banner. A validly formed 0.15.2 selection yields `driver_version_unsupported` before credential access, private projection or driver execution. Independent archive, executable and banner mutations still refuse. Host and recipe launches resolve the same release. Claude 2.1.329, Codex 0.172.0 and dsh 0.2.2-rc.1 retain their pins.

   | Release field | Required value |
   |---|---|
   | Version | `0.17.0` |
   | SHA-256 of brokkr-linux-x86_64.tar.gz | `77dc57a5f436b3001be82dc6f9401e824fd866f0677735e3df663b20c971ce0e` |
   | SHA-256 of extracted brokkr | `e54ca62ade259152eeed91e0776ed1e65427fe6a21a977733b0724f62e18a8d6` |
   | Version banner | `brokkr 0.17.0` |

2. For all three nested families, a retained 0.15.2 paid row reads under its original CLI profile, surface, product identity, assignment and contract binding. Reporting validates the original required usage companion and returns its recorded totals. Missing or substituted companions refuse. Reads preserve original bytes and historical transcript presence or absence. Resume requires the original product and contract identities, including at a reused executable path. A changed binding cannot start an outstanding paid chunk. History confers no launch eligibility.
3. The wrapper completes the ordered forge-driver/v1 exchange with 0.17.0 shapes. It sends hello, receives capabilities, starts the effect, matches accepted, checkpoints and the terminal result to the attempt as required by the protocol, then shuts down. A transcript checkpoint identifies a file. An identical descriptor repeated on the family finish agrees. Invalid order, conflicting locators and missing finishes retain their existing refusal or interrupted semantics. Only the validated family finish supplies session-final usage where available.
4. Production nested parsers replay both December 5 session files and recover, in order, get latest email, wait for code and list attachments, with linked success, success and tool error. Claude completes on settled EOF after its observed finish despite ending with cost-state. The dsh turn/end and observed finish permit completion, and its built-in write contributes no Swarmail call. The December 4 interrupted dsh and finished Codex cases still pass.
5. The shipped `NESTED_LIVE_PROVED` slice is empty. Every production nested route reaching an exit records `source_unsupported` for messages, calls, arguments and results while preserving usage. No historical transcript is synthesized.
6. Both eval guides identify 0.17.0 and the single outstanding live placement proof for each family. The wrappers proof table dates the pinned Claude and successfully exited dsh observations and preserves Codex's December 4 proof. Where feasible, a separately runnable ignored offline test checks the real staged driver's reported homes with inert CLIs under the wrapper environment. Document invocation and observed scope.
7. Every applicable gate in the [house inventory](../../docs/house-rules.md#gates--part-of-every-change) passes on the implementation candidate. Attribute CI-only proofs to CI. Use offline fixtures and synthetic credentials throughout local verification.
