# Plan for the nested placement record

## Technical context and research

The Rust eval workspace owns both halves of admission. The runner consults the trial's via-brokkr profile. The wrapper maps its paid direct selection to its via-brokkr twin. Both consult the same slice in `evals/src/transcript/nested.rs`. Its empty value implements the disposition in the spec. The December 6 evidence answers the physical-placement question for all three families. It has no paid locator to join to any of the observed paths. The intake result and the checked-in records supplied the issue framing. External issue comments were unavailable in the offline workspace.

## Project structure and contracts

- In `evals/src/transcript/nested_tests.rs`, reuse the private-HOME tree and read helpers. Put distinguishable synthetic payloads in the two dsh siblings. Compare the returned bytes, remove only the v4 file and require absence. Exercise the existing ambiguous-directory refusal. The reader already opens a fixed leaf after discovering a unique session directory.
- Keep the empty-table and unsupported-route assertions in the unit, capture and wrapper launch suites. Exercise exact matching with synthetic tables, including each retired via profile and a different driver literal. Keep the nonce, two-home isolation, unsafe locator, overflow and finish tests. A valid unfinished exchange may retain an interrupted prefix under synthetic admission. A protocol or identity failure supplies no evidence.
- In `evals/tests/wrappers_launch/retained.rs`, extend the existing retained-row equipment with an explicit historical 0.17.0 paid row, completed usage companion and metadata-v2 transcript binding. Construct these as historical input independently of current launch admission. Verify through the artifact reader and report path, checking usage totals, transcript reasons, binding and original bytes after reporting. Retain the 0.15.2 case and its drift checks.
- In `evals/tests/baseline.rs` and the wrapper identity tests, fix the declarations, route, portable driver path, CLI and driver digests, driver version, platform and family flags. Pin independently derived pre-listing outputs for the product and each family contract. The product constructor hashes the declaration including profile and argv. The nested identity hashes the pins, platform and flags. Compare the public constructors with the fixed expectations. Use the existing test-only lookup to demonstrate the switch decision can differ for those same inputs. A synthetic driver path has its own product ID.
- Update the transcript sources table, nested files, activation and remaining-proof text in `evals/wrappers.md` and matching current-state text in `evals/README.md`. Identify the offline result that observed all three roots. Append the factual status to `docs/decisions/0145-nested-session-locators.md` during implementation. State the operator merge choice and future live acceptance in the PR handoff.

## Constitution check and verification

This change needs only offline fixtures and records. Production admission stays empty. The frozen store, await and pruning guarantees, ingest extraction, direct routes, pins, accounting and dependencies require no edits. Work excludes comparison benches, docs/evals, scripts, CI, brokkr configuration, load proofs and live driver or CLI runs. Use repository-relative evidence links. Preserve branch history.

For a quick check, run the nested unit tests with `cargo test --manifest-path evals/Cargo.toml --locked --lib nested`. Run the retained, baseline and wrapper integration suites against the candidate swarmail executable. For delivery run the complete local gate inventory, including both locked workspaces, recipe compilation, coverage and its selftest, publish and seal proofs, and license check. Use the verifier's fail-closed native-tls check and leave CI-owned proofs to CI. [House gates](../../docs/house-rules.md#gates--part-of-every-change)

## Risks

- A private-home path and concurrent driver can coincide even when the descriptor points elsewhere. Record the missing family-specific identifier. Keep every listing conditional on that match or an operator ruling. Collecting additional live evidence needs separate authorization.
- A directory-wide singleton check at the fixed dsh leaf would discard every observed session with a lock. Bound the regression to the existing reader and test the lock-only case as well as a readable session.
- A report assembled from current admission could silently reinterpret old leaves. Read and verify a historical fixture through the ordinary entry points and compare the bytes after reporting.
- Once correlation exists, a wildcard entry or a moving driver constant could transfer evidence across pins. Future review should add only the proved via profile paired with literal `"0.17.0"`, drive that pair end to end using the shipped table and an inert producer, and require switch issuance, bounded file projection and independent usage. Keep the other pairs' refusal expectations until each qualifies. Record the three proofs per actual listing in 0145.
