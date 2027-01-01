# Rattle Book and Companion Code — Regression Audit and Independent Re-audit

**Date:** 2027-01-01  
**Disposition:** Previous mechanical checks pass; substantive audit is partially resolved. **HOLD publication-level technical sign-off.**  
**Scope:** Technical correctness, manuscript coverage, examples, the print-shop application and its ten checkpoints, proof evidence, public usability, and regression against the earlier content-and-code audit. This is a read-only review; no repository files were changed.

## 1. Immutable audited versions and sources

- Book main: [0c4067692804b067c2a6dd3d4bcbf78be9f4daeb](https://github.com/opendomain/rattle-book/commit/0c4067692804b067c2a6dd3d4bcbf78be9f4daeb).
- Companion main: [3eaa90fddea327877c39d4f1090d626f3298db43](https://github.com/opendomain/rattle-book-code/commit/3eaa90fddea327877c39d4f1090d626f3298db43).
- The companion BOOK_COMMIT matches the audited book. Both repository ZIP archives passed integrity checks and identified these commits.
- Prior audit: [book editorial/content-and-code-audit.md](https://github.com/opendomain/rattle-book/blob/main/editorial/content-and-code-audit.md).
- Reference: [The Rust Programming Language](https://doc.rust-lang.org/book/), [Rust chapter list](https://github.com/rust-lang/book/blob/main/src/SUMMARY.md), [Rattle upstream](https://github.com/anthropics/rattle), [Rattle guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md), [language reference](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md), [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md). The project pins upstream 3237c1496bb7566637d2bacf51c67d8c984d4e56; the current online documentation is a coverage reference, not evidence that every feature is implemented by the pinned build.

## 2. Executive assessment

The manuscript and code improved substantially. All ten checkpoints now have matching public stage names, the reservation-by-ID design fixes the previous wrong-job cancellation defect, and the expanded Rattle verification registry covers all actual example Bazel package roots. The book is now suitable for another technical review cycle, not yet an unconditional claim that the print shop's complete business correctness is formally proved.

The strongest new findings are (1) confusing an unknown physical outcome with a safely retryable pending reservation, (2) lack of formal per-ID ledger/history invariants and accessible mutable state, and (3) an evidence checker that accepts false provenance or CLI transcripts with the wrong exit status. The latter two checker issues were reproduced locally using controlled Python tests; the application issues are static source counterexamples, not newly executed language-level tests.

## 3. Verification results

| Check | Result | Evidence |
|---|---|---|
| Manuscript structural and release checker | PASS | Local tools/check.py and tools/check.py --release |
| Listing pointers | PASS | 484 correct, zero stale, zero missing |
| Expected output metadata, chapter index, case generator, checkpoints | PASS | Local --check commands |
| Public checkpoint names | PASS | 10 stages, zero name differences; not behavioral equivalence |
| Diagrams and comparisons | PASS | 10 and 154 respectively |
| Web edition checks and build | PASS | Local tools/web.py --check and tools/build.py; 45 XML-family EPUB entries parsed |
| Rust examples at current book SHA | PASS | 175 examples, 0 failed; 12 extra Rust listings compiled, 0 failed |
| Rust app tests, fmt, clippy, checkpoint tests, contract model, shell syntax | PASS | Current book code job |
| Rattle complete role registry | PASS on recorded prior run | 56 passed, 0 failed; 56 current source hashes match checked-in records |
| Rattle run on exact current tip | NOT independently observed | Current push skips proof/release; previous companion run tested earlier SHA |
| Full shared state/exit behavior in both languages | PARTIAL | Shared stdout fixtures, Rust exit checks; Rattle verifier ignores exit status |
| Semantic application verification | PARTIAL | Proofs of specified clauses, not complete business invariant |
| Publication layout | PARTIAL | PDF metadata and build checked; not a page-by-page visual inspection |

Exact current book CI: [run 121](https://github.com/opendomain/rattle-book/actions/runs/53147058599), [code job](https://github.com/opendomain/rattle-book/actions/runs/53147058599/job/164577578352). Editorial and code jobs succeeded; proof and release jobs skipped on push. Prior companion [Rust run 20](https://github.com/opendomain/rattle-book-code/actions/runs/53114686973) and [Rattle run 23](https://github.com/opendomain/rattle-book-code/actions/runs/53114686992) succeeded at companion SHA 7462f847a31d1425671b3e4951e07808a655ad59. The [Rattle job log](https://github.com/opendomain/rattle-book-code/actions/runs/53114686992/job/164476170674#step:6:173) documents 56 passing roles. The complete run took approximately 1h46m. Its downloadable evidence artifact could not be retrieved (timeouts), so the logs and committed hash records were inspected, not independent artifact contents. No local rustc, Cargo, Bazel or Rattle compiler was available; do not mistake local structural checks for direct compiler execution.

### Interpret the proof statistics correctly

56 registered roles: 40 proved builds, 1 proved CLI build plus stdout comparison (answers), 9 expected proof rejections, 2 expected build refusals, 1 compiled, 1 tested, 1 ran, 1 deliberately unproved. A passing negative control means expected rejection, not a proved implementation. Current manuscript listing evidence occurrences: 132 Verified, 62 Compiled, 199 Tested, 10 Expected proof failure, 2 Expected build failure, 87 Illustrative fragment, 10 Unverified. Counts are listing occurrences, not unique independent proofs. A proved build establishes the obligations presented to its compiler, not unstated requirements.

### Cross-repository equivalence

326 common example files are byte-identical; the book's private examples/outputs.txt is intentionally not exported. Of 373 common printshop files, only intentional checkpoint README wording differs. Three shared public verification scripts and the human-readable historical Rattle results are identical. The public repo lacks the book's machine-readable records/verified.json; this is an evidence availability gap, not a source-code discrepancy. The book has 23 chapters, 10 appendices, approximately 168,273 whitespace-delimited words including code, and a 566-page 8 × 10 inch PDF. EPUB structure and HTML generation passed; no visual layout certification is made.

## 4. Regression against original audit acceptance criteria

| Original criterion | Status now | Remaining requirement |
|---|---|---|
| 1. Immutable version links, synchronization, no stale pointers | PASS for current snapshots | Keep enforcing public export on release |
| 2. Every listing indexed, exact command/output and evidence | PARTIAL | Chapter index omits companion checkpoint commands; associate every output occurrence and invocation, not just any matching source-file output |
| 3. Complete request/ledger/printer lifecycle | PARTIAL | Previous cancellation-by-ID issue fixed; timeout/reconciliation and invariant gap remain |
| 4. Shared fixtures cover full state and outcomes | PARTIAL | Add exit status, error cases, modeled history, protocol normalization and mutation controls |
| 5. All Rattle roles and checkpoints on pinned toolchain | PASS on recorded sources | Fresh exact-tip proof run, runtime checkpoint verification and independent artifact inspection still outstanding |
| 6. Evidence distinguishes proof, compilation, tests, controls and exclusions | PARTIAL | Categories substantially improved; proof/axiom policy and provenance must be validated |
| 7. Current-run artifact with complete invalidation | FAIL | Checker accepts stale/fabricated metadata; build policy not wholly included in digest |
| 8. Public-only install and full reproduction | PARTIAL | Export evidence, fix obsolete commands/index, clean-host exercise |
| 9. High-priority Rattle feature exercises with appropriate evidence | SUBSTANTIALLY MET | Finish remaining full application specs, operational exercises, FFI execution and performance evidence |
| 10. Independent formal review and clean-machine reader pilot | NOT VERIFIED | Commission independent technical/formal review and clean-machine pilot |

Notable repaired code: ledger holds and closed states, by-ID settlement/release, wrong-ID/copy/repeat cancellation tests, integrated duplicate requests, printer state transitions, retry semantics for duplicate concurrency batches, shared transcript protocol, expanded control cases and ten compiled/proved Rattle stage checkpoints. Many items previously missing are now present: Slot, ghost fields and Seen, ghost trait members and generics, limited_to, total_if, nested lock levels, async cancellation and ghost stream/channel, raw pointer proof, SIMD and assembly examples, const/edge cases, mixed library and recursion proofs, negative obligations. Do not re-add already implemented examples as if they were missing.

## 5. Independent findings

Priorities: P0 = correctness/evidence release blocker; P1 = important next-release improvement; P2 = editorial/usability.

### P0-1 — Timeout means unknown physical result, not a safe retry

Sources: printshop/rust-app/src/s07_printer.rs, printshop/rattle-app/printshop/src/s07_printer.rt, both shop CLIs, printshop/transcripts/replies.txt and manuscript/17-printer.md:485 (Chapter 16).

Both implementations leave a timed-out job Pending. A second print call sees the hold and sends the same pages again. The Printer interface receives the number of pages rather than an external idempotency ID. The shared replies transcript deliberately times out twice then cancels. The book says a late or repeated call cannot print or charge twice, which is only true for a terminal job, not for an ambiguous in-flight action.

Static counterexample: credit 10; submit ID 1 for 4; printer physically prints but reply is lost; print ID 1 again; it can print 4 additional pages; cancel can refund the still-held 4 although output was already produced. The current implementation uses a fake printer, so this is a failure of the modeled guarantee, not evidence of an actual device incident.

Repair: distinguish Pending, InFlight, Unknown and terminal states; on timeout, preserve hold and identity; do not resend or refund without a verified device outcome (or an explicitly idempotent device protocol). Pass job ID to printer, reconcile by ID, reject contradictory reconciliation or model it explicitly. Explain restart and device-side deduplication boundaries. Add matched Rust/Rattle fixtures for duplicate/late responses, lost response after physical success, cancel while unknown, reconciliation, and exactly-once ledger settlement. Add an instrumented fake counting physical deliveries, not merely ledger state. Correct Ch16 wording and generated checkpoints.

### P0-2 — Application-proof boundary: totals are not a per-ID invariant

Sources: printshop/rattle-app/printshop/src/s04_ledger.rt, s06_requests.rt and s07_printer.rt; Rust s04_ledger.rs and s06_requests.rs; Chapters 10, 11, 15, 16.

Previous bug is repaired in the implementation: holds and closed history permit id-bound settlement, and Rust tests exercise repeat/wrong-ID operations. But the Rattle ledger's ghost invariant only asserts available+reserved < 256. It does not say the sum of active holds equals reserved, that IDs are unique, that each closed ID identifies an earlier hold, that closed and pending are disjoint or that terminal transitions cannot recur. hold's ensures clauses constrain arithmetic; Shop::submit has no full history contract. Fields on Rattle ledger are public; both shops expose the ledger. In Rust a caller can replace shop.ledger after submission, then replay the earlier ID and receive Accepted with no corresponding hold. Held's public fields also let a caller manufacture a cancellation token; if multiple ledgers share IDs, specify token scope/authority. The current manuscript makes some of these proof limits explicit; keep that honesty.

Repair: define mathematical history and active-hold model, initial credit/spent conservation, uniqueness, transition relation, and immutable replay mapping; encapsulate mutation; define scope of job IDs and tokens; prove each mutation preserves invariants and frame conditions. Add verification-negative controls that preserve aggregate arithmetic yet violate identity/history. Prove integration of submit, print, cancel, and reconcile, not only isolated arithmetic functions. If the proof remains incomplete, designate it explicitly as a partially specified case study.

### P0-3 — Release proof provenance and invalidation can be bypassed

Sources: tools/check.py, tools/verify.py, workflows and records/verified.json.

Controlled local reproduction on disposable copy: altered one existing result's compiler to bogus, run to bogus and date to 1900-01-01; tools/check.py --release returned 0. Appended a comment to the associated Rattle source and the same checker returned 1. This demonstrates that source invalidation works but provenance is unchecked. No repository was modified.

crate_hash includes pinned upstream and compiler SHA, command, workspace config, package and discovered local dependencies, and CLI fixtures. It does not bind verdict policy/diagnostic text or verifier/setup source itself. check_toolchain checks upstream HEAD and compiler digest but not dirty upstream source. The verifier seeds old records; a nonmatching --only selection returns a success summary with zero checks. A successful build is taken as a proved verdict for roles labeled proved; proof flags, trust assumptions/axioms and exact verdict should be explicit and checked.

Repair: schema-version manifest with exact audited commit, upstream/clean-tree and compiler digest, proof mode, expected and observed verdict, run/job ID, timestamp, log/artifact checksums, policy/config digests; fail unknown/empty selections; ensure release consumes the complete manifest generated by that release's proof job. Test metadata mutation, policy mutation, dirty tree, missing artifact, modified fixture and stale run rejection. Preserve historical source-hash evidence separately from release attestations.

### P0-4 — Rattle transcript tests can pass despite runtime failure

Sources: tools/verify.py run(answers), printshop/transcripts, Rust integration tests.

Controlled local mock test: with matching stdout and exit code 99 (plus mock stderr), the Rattle answers verifier returned True. With an empty fixture directory it also returned True. These were real Python tests of the verifier logic with mocked subprocesses, not actual failures observed in the Rattle executable. Rust tests check stdout and exit code. Rattle should do the same, including malformed-input exit 2. Explicit fixture manifest, assert all required files exist and counts match; compare status, stdout and defined stderr policy; require each fixture exercised. Add negative mutation test.

### P1-1 — Rust and Rattle CLI do not accept exactly the same grammar

Rust shop.rs uses split_whitespace; Rattle shop.rt uses split_ascii_whitespace. For example an open command with a nonbreaking space between verb and amount is split by Rust but not by Rattle. Empty/comment-only input can also end with success without opening a shop; decide whether that is valid. Formalize ASCII-only or Unicode whitespace semantics; validate integer grammar/ranges, overflow, trailing tokens, CRLF, malformed encoding, line length and empty sessions. Add shared fixtures and expected stderr/exit. This is a source-based mismatch, not a fresh language execution.

### P1-2 — Checkpoints compile, but Rattle runtime stage behavior needs evidence

The registry runs Bazel build for all ten Rattle checkpoints; Rust runs stage tests. A proved build provides valuable evidence but does not establish identical example output or full stage behavior. Add stage-specific Rattle runtime/test targets and a per-stage behavioral contract. The parity checker compares names, not functional semantics. Use a shared test vector manifest plus both language adapters; test final balances, per-ID status, histories, rejection causes, and external effects; introduce intentional divergent behavior to prove the harness detects it.

### P1-3 — Public reproducibility and stale documentation

- examples/README.md has obsolete wording about incomplete print-shop proofs even though 56 roles passed. Its generated chapter index lacks corresponding Rattle checkpoint run/build commands; add exact workspace, target, evidence, expected output and prerequisites to the generator.
- records/rattle-run-results.md is historical and describes uncompleted app proof/checkpoint/control coverage; add latest dated entry rather than erase historical facts. Export a sanitized machine-readable evidence bundle, with immutable release and CI links.
- printshop/transcripts/README.md and shop.rt comment reference Blood and a blood-app command that does not exist in these repositories. Identify Blood as external/reference only, or supply a working implementation if promised. Appendix J already appears Rust-specific; align the protocol docs.
- editorial/rust-book-coverage.md contains historical claims that no Rattle examples have compiled and stale chapter numbers (modules, tests, iterators, performance and Cargo). Update or explicitly mark the map historical. Maintain anchors automatically.
- Public tools/check_all.py and verify.py provide useful coverage but differ from the book CI scope. Supply one supported reader command for full Rust and Rattle verification, clear installation/pin, negative-control semantics, and correct nonzero failure status. Test on clean Linux.

### P1-4 — Missing runnable .NET/Windows companion

Appendix A shows a Rust Cursor-based protocol example but no .cs or .csproj appears in either audited repository. Now that the Rattle stdin/stdout CLI exists, add a C# project that calls its protocol, with robust stdout/stderr handling, exit status, timeout, cancellation and transport failure. A Windows client using an authorized remote Linux host or VM is a useful non-WSL option; do not imply native Windows compiler support. Document version pinning and platform limits. Include executable tests and a small CI job for the Windows client with an appropriate fake or remote Rattle endpoint. Distinguish this from FFI and native Rust DLL interoperability.

### P1-5 — Examples and evidence need tighter linkage

The current output checker substantially improves binding compared with the first audit; however it accepts a match in any one output block for a source file with multiple appearances. Bind each output listing by unique identifier, exact invocation/inputs and edition. Labels for Rust are inferred from file membership/test classification, not an independent per-occurrence receipt. Publish a chapter-to-file-to-test manifest, include checkpoint examples, and validate each printed code/output pair. The 87 illustrative and 10 unverified labels are not automatically defects; each should state why it is not runnable or supply a reproducible environment where useful.

### P1-6 — Trust, FFI and performance

Preserve upstream research-preview and trusted-base warnings. Clearly separate safety of Rust examples, verification under Rattle specs/axioms, resource/availability limits, and intentionally unproved boundary code. FFI build-only evidence is not actual runtime interoperability; include a small native library test or isolated documented execution where supported. Performance chapter has SIMD, assembly and scalar examples; publish measured dev/optimized results with machine, compiler, workload, oracle, repetitions and variability, not inferred speedup claims. Chapter cost.sh is not verified in the current evidence inventory. Exercise Cargo workspace script (it exists, so do not recreate it) and corresponding Bazel dependency invalidation in CI.

## 6. Fresh chapter and content coverage review

The official Rust Book provides reference coverage, not a requirement to duplicate its language or text. Rattle-specific features deserve more depth than Rust analogies where the semantics differ.

| Book chapter(s) | Coverage conclusion | New or remaining actionable content/code |
|---|---|---|
| 1–3 motivation, promises, first build | Substantive original exercises present | Fresh Linux installation exercise, compiler and proof-mode distinction; stable exact commands and portability notes |
| 4 contracts, 5 types | Major improvements including proof holes/casts/edge examples | Explicit frame conditions, proof obligation failures, mutation that passes a weak contract |
| 6 admission, 7 failure/totality | Admission/error and conditional resource concepts illustrated | Exhaustive edge cases over domain and status effects; distinguish timeout/resource limit from correctness |
| 8 ownership and 9 proofs/traits | Slot, ghost data, proof and trait member examples now present | A complete exercise connecting linear capability ownership to cross-ledger identity and trust |
| 10 ledger, 11 cancellation | Concrete by-ID code fixed | Formal active-hold sum/history, inaccessible state, valid token provenance |
| 12 traits/generics, 13 iterators/recursion | Hostile/ghost-trait, recursive examples present | Prove data-structure traversal preserves per-ID facts; caller/implementation framing, termination exercise with expected rejection |
| 14 tooling and dependencies | Cargo workspace script and mixed Rattle package examples exist | Test scripts with pinned dependency changes; proof cache invalidation and clean platform instructions |
| 15 request IDs, 16 printer | Integrated app/CLI present | Unknown-outcome state machine, dedup device, reconciliation, durability/restart boundary, formal submit history |
| 17 concurrency and async | Locks, async cancellation, channels and repeated-batch policy expanded | Shared behavioral tests for worker outcome/poisoning, cancellation and late results; real stage execution |
| 18 memory and FFI | Raw pointer proof now exists | Executed isolated FFI boundary example, assumptions and safety conditions |
| 19 hand proof | Actual proof examples now present | One full application invariant derivation and rejected mutant; connect proof and executable integration |
| 20 performance | SIMD and assembly examples present | Reproducible measured benchmarks and scalar equivalence controls |
| 21 tests, 22 evidence | Large registry, controls and release checks now exist | Strengthen fixture status, provenance, artifact verification and complete public runnable stage suite |
| 23 AI-assisted workflow | Review and proof limitations addressed | Demonstrate weak spec mutant that builds, then strengthen specification to reject it; human checklist and no-proof-mode distinction |
| Appendices A–J | Broad supplementary material | Runnable C# project, current code/status map, clean install, technical index with stable anchors and evidence glossary |

Editorially, distinguish teaching examples from production readiness; make it easy for a Rust engineer to recognize when a Rust idiom transfers and when Rattle requires a different proof/type/resource model. A conventional technical-term index and glossary linked to actual code/proof examples would improve navigation in a 566-page book. Do not present the comparison table as complete language compatibility or promise implementation coverage beyond pinned upstream.

## 7. Release gates and proposed work order

1. Fix timeout/unknown-outcome lifecycle in both apps, all checkpoints and manuscript. Add a shared counted printer oracle and late/repeated/cancel/reconcile fixtures. Acceptance: no unsafe resend/refund after unknown; after positive reconciliation exactly one debit; after proven non-print exactly one release.
2. Implement, specify and prove per-ID ledger/history invariants or revise claims and mark limits. Add negative control changing IDs while preserving numerical totals.
3. Harden verifier/manifest and transcript harness. Acceptance: the four local checker probes below produce expected failing status for tampered or empty cases, while all valid cases still pass.
4. Normalize CLI grammar; test all shared status/output/error cases and stage runtime behavior. Add deliberate cross-language mismatch detection.
5. Bring public docs, indices, evidence export, .NET sample and measured performance/FFI note up to date. Use a fresh Linux host and Windows client pilot.
6. Rebuild book HTML/EPUB/PDF, check generated sources and links, independently inspect print layout, run full pinned Rust and Rattle proof/test suites on release SHA, attach current-run evidence, and verify reproducibility from public-only checkout.
7. Obtain a formal-methods reviewer and reader pilot before calling the book publication-audit complete.

### Required checker regression tests (observed vs desired)

| Probe | Observed | Desired |
|---|---|---|
| Existing record with bogus compiler/date/run | release exits 0 | reject |
| Source mutation with unchanged record | release exits 1 | reject (already correct) |
| Mock Rattle executable stdout correct, exit 99 | answers passes | reject |
| Empty transcript folder | answers passes | reject |

The last two probes mocked successful build and subprocess output to isolate verifier logic. They are not claims that a real Rattle run exited 99 or had missing fixtures.

## 8. Reproduction commands and limitations

From audited book root:
```sh
python3 tools/check.py
python3 tools/check.py --release
python3 tools/pointers.py
python3 tools/expected.py --check
python3 tools/chapter_index.py --check
python3 tools/parity.py
python3 tools/cases.py --check
python3 tools/checkpoints.py --check
python3 tools/diagrams.py --check
python3 tools/comparisons.py --check
python3 tools/web.py --check
python3 tools/build.py
```

From public repo use the documented pinned setup followed by tools/check_all.py and tools/verify.py; inspect their scope and prerequisites. For release, use the full proof and release workflows, not only an ordinary successful push. CI evidence is linked above. This review did not run a local Rust/Rattle compiler, independently recover the full Rattle evidence artifact, execute fresh current-companion-SHA CI, or visually inspect all pages. Static source concerns require regression tests in both languages. Accordingly the current edition passes the verified mechanical checks but does not pass all of the prior or fresh audit's release criteria.

No files were committed or changed in either repository during this audit.
