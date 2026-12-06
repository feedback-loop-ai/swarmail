# Implement the evidence and exact-answer checks

## Technical context and constitution

Use the existing Rust benchmark clients, HTTP fixtures, standalone evals workspace and draft JSON schemas. This is setup and result verification under accepted 0132. Swarmail's synchronous insert, subscribe-before-check, oldest-only pruning and ingest-time extraction keep their current contracts. The affected latency samples already require the requested message. The Alkemio finding describes the executable selected by the lock. These facts belong in one dated record under 0132 and require no new ruling or dependency.

## Bounded setup

In tests/mail_compare/api_section.rs separate the fallible whole-store scan from the seed wait. Pass a Tokio deadline into Client::all_ids and api::settled in benches/mail_compare/api.rs. Its 100 ms cadence and last-answer handling already implement the required policy. Check support for enumeration explicitly. Keep the successful IDs and validate cardinality and recipient partition before mutation. After mutation call the fallible scan directly once with a bound. Adopt simplicity's small helper and robustness's adversarial postcheck fixture. Retrying the whole proof or wrapping the pager in a general retry could hide an acknowledged mutation whose effect was still invisible.

Trace ignored entry points in tests/mail_compare.rs, tests/mail_compare/eight_targets.rs and tests/mail_compare/ (API, wait, suite and cost proofs). In particular:

- In the MailSlurper wire-corpus capture and source-build adapter test, require a complete page consistent with totalRecords and use that very reply. A reported total alone cannot supply IDs. Check the Mailpit/MailHog capture and adapter setup for the equivalent race.
- Inspect the older Mailpit cap probe, 262-message scan, MailHog 1,200-message loop and eight_targets::listed_all used by round-trip, hostile-input and cap tests. Carry each original deadline into the scan or cap its future there. Distinguish typed page movement and shortfall from refusal, malformed replies and excess. Preserve the cap probe's legitimate range and oldest-survivor check. Reuse classification at the proof boundary where native, adapter and v3 wire error types differ.
- Leave strict assertions in the MailHog event-before-backstop proof, initial emptiness and post-fill scans. Keep the existing measured fill/prepare path and v3 pager/POP3 transport. Adopt robustness's terminal-error audit over simplicity's optional cleanup of catch-all retries. The extra fixture cases buy an immediate diagnosis for a genuine refusal.

## Retention evidence and storage record

Compare binaries.sha256 with the v5 executable and checked loader. Use the inspection files below as a chain in the README and #433 record, with one owned document as the existing capability citation. Copy cited bytes intact to distinct names under docs/evals/sources/alkemio-mailslurper/. Group the record by the three #432 questions.

| Question | Evidence and interpretation |
|---|---|
| Which options can select retention? | flag-registrations.txt has exactly two flag.String calls in main.init and one Parse. The constant pairs are logformat/simple and loglevel/info. packages.txt and environment-reads.txt account for other application option sources. |
| What does the loader really decode? | config-loader-calls.txt and config-loader-disassembly.txt connect setupConfig, config.json, the file loader, allocation at 914bfe and json.Unmarshal at 914c70. config-struct-runtime-type.txt identifies the new struct and matching pointer handed to Unmarshal. No default initializer intervenes. The table below accounts for all 25 fields. |
| What can delete mail while running? | own-interface-tables.txt, struct-layouts.txt and delete-callers.txt resolve the seven own-package slot-0x28 call sites. Only the registered DeleteMail handler uses the storage prune slot, after translating the requested prune code. The other receivers are connection/error, session or JWT interfaces. own-sql-strings.txt, removal-text.txt and sqlite-delete-disassembly.txt separate application mail/attachment deletion from SQLite housekeeping. background-work.txt and receiver-disassembly.txt identify the indirect goroutine as the database receiver using StoreMail at 0x58. The two timers wait for a worker and open the browser. Ingest inserts. |
| What happens at process start? | file-removal-calls.txt and storage-startup-disassembly.txt trace setupDatabase through ConnectToStorage, Connect and Create to Stat and Remove before table creation. The restart config and steps 02, 03, 05, 06, 07 and 10 show the deliveries, count of two, stop, file still present, count of zero and changed digest at the same path. Cite both forms of evidence in the draft storage description and README. |

| Omitted value at JSON decode | Fields |
|---|---|
| Empty string | wwwAddress, serviceAddress, smtpAddress, dbEngine, dbHost, dbDatabase, dbUserName, dbPassword, certFile, keyFile, adminCertFile, adminKeyFile, theme, authSecret, authSalt, authenticationScheme |
| Zero integer | wwwPort, servicePort, smtpPort, dbPort, maxWorkers, authTimeoutInMinutes |
| False | autoStartBrowser |
| Nil map | credentials |
| Excluded from JSON | StorageType, tagged with a dash |

Later validation and backend selection can reject or derive values. The timer, SQL and interface inventories cover the pinned application's ordinary calls, including indirect receiver dispatch. Document the slot scan's reflection limit and SQLite's internal C file handling. The input describes this one SQLite backend. Keep the backend, compression qualification and manual prune scope intact.

Use docs/evals/draft/sources.lock.v5.json's existing document representation. For the inspection outputs name dispatcher, 2026-12-06, GNU objdump/readelf 2.46, Python 3.14.4 and executable SHA-256 1c7556f3fd8da6fb6d2f5a66a1cff258c805407028aeb9eda0a2656f46db6379. Cite and lock inspect-binary.py as dispatcher-authored procedure, documenting its disassembly, symbol table and executable inputs. For restart evidence record the same executable and loader 0273b5344fc0b9f687b95ec987ecea9c2be7ef01bf8c111fb99117bc0e2e91a3, date, one host run and placeholder normalization. Describe rendered configuration as a launch input. Adopt simplicity's option to omit the redundant usage transcript. That loses a human-readable corroboration of the two flags but their complete registration is visible directly. Hash archived observations and check their meaning offline. A replay gate could never reproduce server-chosen values.

## Read contracts and client data

Remove the unconditional assignment in benches/mail_compare/clients/mod.rs. Compare the decoded Fetched.id using the existing ID representation. Share a small equality check across by-ID clients and retain MailHog's order of validation and wire cost. Keep local attribution to the requested key in the two raw MIME decoders. Read failures precede fidelity allowances, extraction and success accounting. evals/src/native_source.rs calls the same Client::get in fetch via the path-shared modules. Test that actual caller, without a second HTTP read.

| Module in benches/mail_compare/clients | Already available authority and fixture contract |
|---|---|
| swarmail.rs | src/api.rs and src/model.rs serialize the stored message with id. Change only id in the second response. |
| mailpit.rs | mailpit-swagger.json defines the message-by-ID reply and Message.ID. Exercise its uppercase field. |
| mailhog.rs | mailhog-apiv1.md and mailhog-server-api-v1.go document and implement the single marshalled message. Preserve the existing ID and malformed-response fixtures. |
| mailslurper.rs | The release and source-build pins' mailslurper-service-controller.go and mailslurper-pkg-s-q-lite-storage.go bind GetMailByID to a MailItem with id. Use the existing read wire corpus and Alkemio's alkemio-observe-07-get-by-id.txt. Exercise the shared family rule for the three product identities, with the official binary still blocked. |
| greenmail.rs | greenmail-openapi.yml requires uid and mimeMessage on entries of the user's INBOX folder. Select the unique matching UID regardless of order. A valid nonempty folder containing only other UIDs yields WrongId for this requested read. An empty folder keeps its missing result and duplicate matches stay Incomplete. |
| smtp4dev.rs | smtp4dev-api.xml (GetMessageSourceRaw) and smtp4dev-messages-controller.cs describe raw source. Cite that fact in the module. Exercise its GUID route with valid MIME whose Message-ID differs from the storage key. |
| inbucket.rs | inbucket-rest-apiv1.sh's source command and inbucket-rest-routes.go bind the mailbox/key route to message source. Cite in the module and exercise identical source under two keys. |

For GreenMail adopt simplicity's classification of a substituted UID in a nonempty reply. Reject robustness's proposal to preserve 404 for every missing match and test WrongId only after selection. That would make the wrong-ID fixture unreachable through the documented read. The cost is that a missing UID in a populated mailbox shares the mismatch diagnosis. A folder with the requested UID among neighbours still succeeds. For source-only replies, byte-identical messages are indistinguishable by this route. Inferring a storage key from sender-controlled headers would misclassify legitimate reads.

## Draft data, history and risks of integration

Update docs/evals/draft/protocol.v4.json (Alkemio capability, storage text, change_reason, client digests and unresolved list), docs/evals/README.md and the end of docs/decisions/0132-mail-comparison-protocol-v4.md. In tests/mail_compare/v4.rs scope historical #432 assertions to that record's heading interval. Hash the entire pre-#433 prefix against 11a799ae301abac268187fb61a18c6e3bd891bf35cbe65e3f541a1ea273b2664. Preserve every earlier prefix proof. Update current-state expectations precisely for the changed fields. Keep the independent freeze refusal test with a deliberately open fixture cell.

## Risks

- An inner timeout can reset the outer budget or erase a useful last answer. Use one injected deadline and a paused-clock fixture which includes a final stalled read.
- A permissive postcheck or a comparison after ID substitution could award a false success. Feed a moving post-mutation page followed by a tempting success, and a wrong-ID read with exactly matching body, recipients and subject.
- Evidence imported under the wrong product or a blanket storage diff exemption could silently change other targets. Validate every cited document against its own pin and restrict the draft/v3 difference to the Alkemio storage text and allowed capability changes.
- An earlier passing host proof could be mistaken for final-head evidence. Keep the commit, attempt counts, pins, isolation, seed failure and teardown procedure in the ledger. Only the dispatcher executes those proofs again.

## Quickstart and verification

Run the binary-free fixtures with cargo test --locked --test mail_compare and the candidate-backed standalone eval suite. Compile the bench with cargo bench --locked --no-run --bench mail_compare. Run the complete local gate inventory in docs/house-rules.md within the issue limits, offline, using the candidate binary from Cargo's artifact record. Preserve CI-only and delegated-host obligations as such. The dispatcher procedure runs each exact ignored proof separately with the documented pinned environment, driver-owned hold, load readings, timeout 600, affinity 0–31 and one test thread.
