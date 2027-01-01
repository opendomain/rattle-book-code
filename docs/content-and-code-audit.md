# Proven Code — current content and companion-code audit

**31 December 2026.** Read-only review of the manuscript and companion code, with technical coverage, consistency, correctness, test evidence, and reader experience.

## Executive assessment

The book has improved substantially since the first review. The 23 chapters, nine appendices, quick-start, 154 comparison tables, ten checkpoints, and shared cases cover most major Rust Book topics. The manuscript is 157,821 whitespace-separated words including code. The main remaining task is not writing more prose, but constructing an integrated, reproducibly verified application and original examples of missing Rattle features.

The Rust CI is green. The Rattle release gate is red. The public and private code are synchronized, but there is no recorded Rattle proof result.

### Exact snapshots and reference sources

| Source | Revision |
|---|---|
| [Private manuscript](https://github.com/opendomain/rattle-book/commit/a41826560cea0431063932d0b9d410f9103bb5d0) | a41826560cea0431063932d0b9d410f9103bb5d0 |
| [Public companion](https://github.com/opendomain/rattle-book-code/commit/4fd7fa46bc55d3a21f759e96b93cc16ba76e1fb2) | 4fd7fa46bc55d3a21f759e96b93cc16ba76e1fb2 |
| [Pinned Rattle README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md) | 3237c1496bb7566637d2bacf51c67d8c984d4e56 |
| [Rust Book](https://doc.rust-lang.org/book/) | Online edition consulted Dec 31; edition 2024, Rust 1.99.1 or newer |
| [Current private CI](https://github.com/opendomain/rattle-book/actions/runs/53056020685) | Run 74 for exact book SHA |

## 1. What was verified

| Check | Result | Evidence |
|---|---|---|
| Archive identity | PASS | Both ZIP comments match commit SHAs |
| Example files | PASS | 219 public files, all byte-identical; private-only outputs.txt intentionally excluded |
| Printshop | PASS | 338 corresponding files; only checkpoint README differs intentionally |
| Toolchain configs | PASS | .bazelrc, .bazelversion, MODULE.bazel, RATTLE_COMMIT match |
| Listings/internal local links | PASS (limited checker) | tools/check.py, exit 0 |
| Named public API parity | PASS (names only) | tools/parity.py, 10 stages, 0 differences |
| Case and checkpoint generation | PASS | cases.py --check, checkpoints.py --check |
| Diagrams and comparisons | PASS | 10 diagrams, 154 tables, none stale |
| Web edition | PASS | web.py --check |
| Shell syntax | PASS | sh -n on Rattle setup/check scripts |
| HTML/EPUB build | PASS | Local tools/build.py; all 43 XML-family entries parse, including 39 XHTML files |
| EPUBCheck | PASS in CI | Editorial job succeeded; local EPUBCheck absent |
| Rust outputs | PASS in CI | 164 examples, 0 failures; 11 other Rust listings compiled, 0 failures |
| Rust app | PASS in CI | fmt, Clippy, unit/integration tests, all Rust checkpoint tests |
| Contract transcription | PASS in CI | Rust model; not a Rattle proof |
| Rattle release gate | FAIL | tools/check.py --release, exit 1; 16 packages lack records |
| Proof and release CI jobs | SKIPPED | Current run is push, not workflow_dispatch |
| Independent Rust/Rattle compilation | NOT RUN | rustc, cargo, Bazel, Rattle and AnTT unavailable locally; Rust results independently inspected in exact CI logs |

Evidence counts from tools/check.py: 0 Verified; 57 Compiled; 187 Tested; 6 Expected proof failure (not yet run); 86 Illustrative fragment; 115 Unverified. These count fenced listing occurrences, not distinct programs. Some labels are based on expected test-set membership, not a current evidence manifest.

Earlier defects fixed or improved: EPUB invalid XML and single-document construction, charge_once flag, refusal replay, admission bypass, safe handling of C abs(i32::MIN), reserve/settle/release balance contracts, quick start, shared tests and ordinary Rust CI.

## 2. Critical correctness blockers

### P0-1: A paid job can still refund a different job's reservation

Files: printshop/rust-app/src/s04_ledger.rs:34–95, corresponding Rattle s04_ledger.rt, s07_printer.rs:33–42 and .rt counterpart.

The ledger records holds by ID, but settle/release operate on aggregate page counts and do not consume an individual hold. Cancel checks the historical (id,pages) pair, cancellation list and aggregate reserve. A previously settled job may improperly cancel against another job's reservation.

Proposed Rust regression test (not compiled here; confirmed by static trace):

~~~rust
use printshop::s04_ledger::{Ledger, Held, cancel};

#[test]
fn settled_job_cannot_refund_another_jobs_hold() {
    let mut ledger = Ledger::new(10);
    assert!(ledger.hold(1, 4));
    assert!(ledger.hold(2, 4));
    ledger.settle(4); // represents completion of job 1
    let mut old_job = Held { id: 1, pages: 4, cancelled: false };
    assert!(!cancel(&mut ledger, &mut old_job));
    assert_eq!(ledger.model(), (2, 4));
}
~~~

Current source predicts cancel returns true and model becomes (6,0), not (2,4). The very ambiguity of settle(4) is the problem: it cannot identify which job completed.

| Event | Available | Reserved |
|---|---:|---:|
| Start | 10 | 0 |
| Hold job A=4 | 6 | 4 |
| Hold job B=4 | 2 | 8 |
| Settle A | 2 | 4 |
| Incorrectly cancel A | 6 | 0 |

**Fix:** a single reservation state machine keyed by job/request identity; Pending, Settled, Released, Canceled, and Unknown states; settlement/release by ID or a capability/token; invariant connecting aggregate reserved balance to the sum of all active holds. Add regression cases for settle after cancel, cancel after settle, duplicate printer replies, interleaved jobs, cross-ledger misuse and timeout reconciliation. Constrain the public API so raw aggregate release cannot bypass job identity.

### P0-2: Retry/cancellation/printer guarantees do not compose

s06_requests.rs:35–56 and equivalent .rt call reserve(pages), not hold(id,pages). The request history is unrelated to the registry that cancel consults. The Rattle Shop::submit has no functional contract. Rattle cancel explicitly acknowledges that once-per-ID behavior is not stated. The printer operation has only an aggregate-pages precondition and not a reservation ID.

Specify the entire request lifecycle and exact history/state updates. A repeated identical request returns its original outcome without mutation, a conflicting payload never mutates state, and a terminal job cannot have its pages settled or returned again. Cover both rejection and success and every relevant field. In-memory request history also disappears at restart; the manuscript discusses crash handling, but persistence/recovery code is not supplied. Add it as an explicitly optional extension or state that the guarantee is process-lifetime only.

### P0-3: Rattle CI cannot currently reproduce the proof

.github/workflows/check.yml:63–83 uses an ordinary hosted runner, checks for printshop/rattle immediately after a fresh checkout and has no provisioning/bootstrap step. verify.py also expects a separate sibling clone for root-level examples, whereas setup.sh provisions the printshop-local clone. Both workspace layouts must resolve.

Even if proof completes, release checks out a fresh working tree and does not download the records/verified.json or logs created by proof. With the current empty file it will still fail.

**Fix:** isolated pinned Linux x86-64/AVX2 runner; provision compiler, AnTT, source and Bazel; use a canonical clone layout; attest compiler binary and source hash; upload proof records, logs, verdicts and axioms; download in release and validate exact source and toolchain. No proof-disable fallback masquerading as success.

### P0-4: The release checker covers only part of the verification surface

- tools/verify.py builds one inferred target per directory (16 registered packages), but does not run printshop_test, execute the main binary, build printshop.o3, run ten Rattle checkpoint builds/tests, or run the FFI demo. scripts/check.sh performs a subset but verify.py does not invoke it.
- A successful build is assumed to be proved. Validate actual proof mode, verdict, declared axioms and unproved modules. Check all targets, including dependencies and test targets.
- Negative controls first build code then match a short substring in a failing log; require the intended proof obligation and exclude syntax, dependency, infrastructure and timeout failures.
- crate_hash covers each directory and the Rattle commit string; not transitive dependencies, MODULE.bazel, .bazelrc, actual compiler/AnTT hashes, proof flags or CI run. Changing a dependency can leave old evidence apparently current.
- check.py --release derives pending names from listed manuscript blocks rather than enforcing the entire target registry. Make all expected target roles mandatory, regardless of whether directly listed.
- Records remain empty. Earlier commit [9ada1b8](https://github.com/opendomain/rattle-book/commit/9ada1b8de329991776305d6b2eff788c066346c6) refers to updating code to what builds with compiler 3237c14, but its commit title alone is not proof of current build, proof or runtime success. Reconcile blanket "never compiled" language against actual recorded outcomes, not guesses.

## 3. High-priority code-to-content connection findings

### P1-1: 152 stale editorial source pointers

editorial/code-examples.md contains 484 explicit path:line and quoted-snippet entries. Comparing the quoted snippet with the current source line (outer whitespace trimmed) yields 332 matches and 152 mismatches. Some lines have moved and some reference outdated syntax. Examples:

- rattle-app/printshop/proofs/Lib.antt:6 is blank instead of the quoted import.
- rattle-app/printshop/BUILD.bazel:10 is const_eval rather than deps.
- s04_ledger.rt:149 is a field, not pub fn run.
- s02_jobs.rt:68 now uses module-qualified types.s02_jobs-MAX_JOB, rather than types.MAX_JOB.

Also, the map explicitly labels 231 key technical claims as not shown in either app. Triage these as runnable code, reference-only, intentionally conceptual, or missing evidence. This is not a count of definite errors. Repair pointers with stable named anchors or validated ranges; enforce in CI. This is separate from the fenced listings, which pass the current checker.

### P1-2: Parity compares names, not semantics

tools/parity.py matches only public item names. The result does not establish equivalent signatures, visibility, contracts, results, state or behavior. Rust Ledger fields are private, while Rattle fields are public. Shared cases exist only for stages 1, 2, 4, 6 and 7. Stage 6 verifies available but not reserved or history. cases.py uses zip on request/outcome lists, potentially truncating malformed data. Enforce input schema, use equivalent full-state assertions and run both languages.

In s08_concurrency, submit_from_threads reuses IDs 0..threads on each invocation, so a second call counts accepted replays as accepted attempts. Explicitly state batch/replay policy and test repeated batches with distinct and repeated IDs.

### P1-3: A coherent final app is missing

Rust main prints numbered examples and connects a Shop to a printer; Rattle main calls independent stage run() functions, often discarding results. They do not run the same request stream or observable lifecycle. Add final equivalent command-line applications reading one transcript (submit, retry, printer reply, cancel, status and reconcile). Compare responses, exit states and final ledger. Preserve existing snippets for teaching.

### P1-4: Public readers cannot run the same check suite

tools/export_code.sh removes examples/outputs.txt. Public repo has no run_examples.py, evidence.py, verification harness, or CI. The README describes a single rustc command and cargo test; the VM guide performs some checks. Publish code-only expected-output or digest fixtures, commands, proof targets, a check-all runner and CI; keep manuscript private. Maintain a public revision/edition tag and link to it from the book; record both commit IDs in results.

### P1-5: Output and evidence association is too broad

run_examples.py checks that a program's output occurs in ANY manuscript text fence, not the associated listing. A swapped or duplicated result can pass. Bind each example ID and command to a specific output block. Eleven other Rust listings compile with --test, which does not always prove the normal executable works. Distinguish libraries, programs, tests, scripts, deliberate compile failures and fragments. examples/ch02/forge.rs is intentionally uncompilable but lacks direct listing coverage; test its intended privacy error. examples/ch21/after.rs is run but not directly referenced by a listing marker; map its results.

Evidence.py derives Rust labels from expected-set membership, not an exact execution record. Require a current CI artifact before calling a listing Tested/Compiled, and keep labels for proof and runtime test distinct.

### P1-6: Correct the dialect explanation

Appendix B and printshop/rattle-app/dialect/src/lib.rs:3 say the .rs dialect has "no proofs asked for." The official guide explains that a proved Rust-dialect build can establish memory safety without handwritten functional contracts; it can still panic, diverge or give wrong answers. Proofs disabled is a separate mode. The dialect BUILD uses the default proved rule. Clarify the quick-start's totality wording: no-starvation assumptions and resource exceptions; async totality is per poll, not eventual completion.

### P1-7: Chapter/checkpoint and reader onboarding

Ten stages for 23 chapters is reasonable, but adjacent chapters can share the same finished stage so readers cannot necessarily reproduce each class of bug from the previous checkpoint. Add chapter-level starter/broken/final targets or explicit diffs, then a chapter/section → path → command → outcome index. The quick-start gives Bazel commands before setup, without exact public clone layout. Add prerequisites, one good and one failing command with actual diagnostics, and distinguish quick smoke check from full multi-hour bootstrap.

## 4. Rust Book coverage review

The existing editorial/rust-book-coverage.md maps all 21 chapters. Its decision to replace the guessing-game and minigrep projects with the original print shop is reasonable; no need to copy the official book. Fix stale chapter numbers: modules/workspaces are Ch. 14, not 15; tests Ch. 21, not 22; performance Ch. 20, not 21. Link sections to actual source/test paths.

| Rust Book subject | Coverage here | Recommended runnable improvement |
|---|---|---|
| 1–3 setup, fundamentals | Ch. 3, 5 | Exact pinned Cargo starter and clean first run; guessing game intentionally replaced |
| 4 ownership and slices | Ch. 8 | Paired Rattle borrow/slice example, UTF-8 boundary failure and proof |
| 5–6 structs/enums/patterns | Ch. 5–7 | Job state machine transitions and rejection test |
| 7 modules/packages | Ch. 14 | Buildable Rust multi-crate workspace paired with existing Bazel crate reuse |
| 8 collections | Ch. 5 | Vec/String/HashMap in all three modes; equality/hash/order laws |
| 9 errors | Ch. 7 | Complete Result-propagation flow, non-panicking rejects |
| 10 generics/traits/lifetimes | Ch. 5,8,20 | Ghost trait members, generic proof with bound, lifetime differences |
| 11 automated testing | Ch. 21 | Actual compile-fail tests, doc examples, per-listing mapping and Rattle tests |
| 12 CLI project | Ch. 16, App. A | Current shell.rs/protocol.rs are standalones; connect CLI/file/stdin/stderr and equivalent Rattle |
| 13 iterators/closures | Ch. 13 | Loop/iterator equality, reproducible benchmark; closure preconditions |
| 14 Cargo | Ch. 14 | Multi-crate Cargo workspace, lock/version policy and dependencies migration |
| 15 smart pointers | Ch. 8 | Rattle-specific linear/Drop comparison, Slot and Seen; distinguish leaks |
| 16 threads | Ch. 17 | Shared concurrency fixtures, verified two-lock example |
| 17 async | Ch. 17 | Multi-future scheduling, runtime cancellation tests, poll-total vs completion |
| 18 OOP | Ch. 5 | Port state pattern and trait objects across all appropriate dialects |
| 19 matching | Ch. 5 | Rattle/AnTT pattern-binding traps and compile-failure controls |
| 20 advanced | Ch. 5,18–20, App. E | Proved raw memory, actual macro expansion, actual SIMD |
| 21 web server | Ch. 16–17 | Current server is a hardcoded one-request example plus separate pool. Integrate lifecycle, bounded input, shutdown, shared state |
| Appendices | B,D,E,H | Index of examples, operator/contract table and pinned references |

Do not expand general Rust material at the expense of Rattle verification; Chapter 5 alone is already about 13,682 words.

## 5. Rattle-specific additions, compared against the official guide/reference/dialect tests

| Priority | Missing or partial content | Proposed chapter and code |
|---|---|---|
| Critical | Actual proof workflow | Ch. 3–4: real diagnostics, .dev --only, named goals, holes and probes, success verdict, pinned toolchain |
| High | Slot<T> and Seen<T> | Ch. 8,10: partially initialized print queue and logical snapshot; no current Slot/Seen example |
| High | Ghost trait members, generic proof | Ch. 9,12–13,20: pricing or queue policy model; trait law, parametric invariant and concrete tests |
| High | Conditional totality | Ch. 7,13: total_if (only in cheat sheet now), panics_only_if, default/partial opt-out and recursive measure |
| High | Effect bounds and ghost state | Ch. 16–17,19: actual proved system-call trace, always io, limited_to/spec, std::algebra channel delivery (no limited_to/algebra example) |
| High | Leveled locking and async | Ch. 17: construct two leveled locks, ghost levels, wrong order rejected; total main where appropriate; cancellation/poll tests in both |
| High | Handwritten separation logic | Ch. 18–19: complete verified memory primitive, requires*/ensures*, ownership and borrowing proof; FFI separate |
| High | Mixed Rust dialect migration | Ch. 5,14, App. B: .rs and .rt in same crate, explicit dialect attribute, safe-only vs functional proof, cfg/edition/drop timing |
| Medium | Numeric edge cases | Ch. 5,20: shifts, signed division overflow, casts, UTF-8 boundaries, NaN/MaybeNan, checked/wrapping arithmetic; actual proof/compiler outputs |
| Medium | Compile-time computation | Ch. 5,14: const fn vs evaluated constants, const_eval, static initialization; runtime proof vs compile-time execution |
| Medium | SIMD and assembly | Ch. 18,20: true Simd lane code, scalar oracle, lane wrap/NaN differences, asm fn/processor restriction; current add_lanes is scalar |
| Medium | Optimization evidence | Ch. 20,22: dev/O3/whole_program, deterministic fixtures, profile/fuel, measured speed; no unsupported performance claim |
| Medium | Tools | Ch. 14,22, App. H: unproved incremental/watch, formatter, expand, AnTT invocation, dependency graph and proof logs |
| Medium | Resource bounds | Ch. 7,22, App. C: heap limits with try_ operations, stack overflow/resource exceptions, type-depth and machine model |

The upstream reference describes proof obligations for operators, optional explicit NaN values, and the possibility of NaN through some float library calls. It documents Slot, Seen, ghost parameters, raw-memory clauses, effect limits and proof holes. Its ordinary Mutex can deadlock; leveled locks and a suitable total main matter to deadlock-freedom. Async totality is for each poll, and linear values cannot survive an await. Show these precise distinctions in original examples, not just prose.

## 6. Chapter-by-chapter implementation backlog

| Book chapter | Key deliverable |
|---|---|
| Quick start / 1 | Real positive and negative build logs, public smoke test and debit boundary fixtures |
| 2 | Caller-side proof; weak contract mutation; rejected mutant |
| 3 | Clean pinned bootstrap or vetted binary setup/logs |
| 4 | Real generated obligations; proof hole → tactic → verified result |
| 5 | Three-way casts/text/generics/pattern examples |
| 6 | Exhaustive admission truth table and no mutation on refusal |
| 7 | Failure category tests, conditional totality, resource limits |
| 8 | Linear job token, Slot queue, borrow/Drop controls |
| 9 | Actual AnTT proof exercises and ghost trait member |
| 10 | Reservation-by-ID state model and global conservation invariant |
| 11 | Cancel-after-settle/copy/wrong-ID regression tests |
| 12 | Hostile implementations rejected for intended obligations |
| 13 | Iterator and recursion proofs with measures and closure contracts |
| 14 | Cargo/Bazel dependency and proof invalidation exercise |
| 15 | Integrated idempotency and explicit restart boundary |
| 16 | Reconcile by ID, runnable protocol, actual I/O claim |
| 17 | Verified two-level locks and shared async/concurrency cases |
| 18 | Memory proof and isolated FFI tests |
| 19 | Complete hand proof and real compiler output |
| 20 | Actual SIMD, scalar oracle, measured dev/O3 |
| 21 | Public check-all, shared complete lifecycle fixtures, precise negative controls |
| 22 | Hash-bound verdict/evidence bundle, release automation |
| 23 | Reproducible AI review with proof-disable/mutant controls, human review of specs |
| Appendices | Runnable .NET process integration, operator/contract index, clean public troubleshooting |

## 7. Public documentation and usability

- printshop README says stage 8 Rust only, but Rattle has concurrency and async demonstrations. Clarify not yet evidenced instead of absent.
- The public VM guide treats intentionally broken examples as FAIL instead of categorizing an expected proof rejection as PASS-negative. Require the exact proof error. Its summary echo can succeed even with failed checks; return a nonzero result for unexpected failures. Test all Rust examples, checkpoints, Rattle tests, optimized builds and proof controls, not just the app's cargo test.
- README/setup should resolve root, application and checkpoint Bazel overrides using one installation path. The root needs a sibling clone; setup.sh creates printshop/rattle.
- Appendix A's protocol is Rust Cursor demo, not an actual Rattle stdin/stdout service or .NET client. No C# project exists. Add original protocol server and Windows .NET client; a remote Linux host/VM is an alternative to WSL. Native Windows Rattle is not supported by upstream. If advertising P/Invoke of the Rust export, supply actual cdylib artifact and tests; Cargo.toml does not declare it.
- Appendix A's retry chapter cross-reference should be Chapter 15 (not 16 alone).
- Add a full publication index and reader-facing stable code URLs, not only private editorial references.
- Current CI warns of deprecated Node 20 Actions runtime; update checkout/upload-artifact versions after checking official release notes.
- Preserve the upstream research-preview, conditional trusted-base, resource-availability and untrusted-code cautions.

## 8. Acceptance criteria for next release

1. Both repositories have version-linked immutable edition references, automated source sync, and no stale pointers.
2. Every listing is indexed with exact command and evidence. Each output is bound to its own source block.
3. Both applications implement and test the same complete request, ledger and printer lifecycle. Counterexample above fails in the current version and passes after repair.
4. Every shared fixture checks equivalent full state and outcomes; deliberate mismatches are detected.
5. Run and record all 16 declared Rattle package roles, ten checkpoints, test harnesses, dev/O3 targets and expected controls on the pinned toolchain.
6. Proof verdicts and axioms/exclusions are part of records; missing results cannot be labeled Verified. Distinguish unproved, compile-only, tested, rejected, and verified.
7. Release job consumes artifacts from the current proof run; any source, dependency, compiler or relevant config change invalidates evidence.
8. A reader starting only from the public repo can execute the applicable full suite with documented fixtures and exact outputs.
9. Each high-priority Rattle feature has a complete original file, explanation, tests, proof or explicit evidence limit.
10. Independent formal-verification technical review and clean-machine reader testing before publication.

## Sources and limitations

- [Official Rust Book](https://doc.rust-lang.org/book/) and [section list](https://github.com/rust-lang/book/blob/main/src/SUMMARY.md).
- [Rattle upstream](https://github.com/anthropics/rattle), [pinned README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md), [Guide](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md), [Reference](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md), [Rust dialect tests](https://github.com/anthropics/rattle/blob/main/rattle/tests/dialect/README.md), [Threat Model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md). Current main guide/reference and pinned README were retrieved; pin final compiler experiments.
- [CI run 74](https://github.com/opendomain/rattle-book/actions/runs/53056020685), [code job](https://github.com/opendomain/rattle-book/actions/runs/53056020685/job/164289414682).
- This is a targeted technical/editorial audit, automated structure/source review, and inspected CI evidence, not a line-by-line copyedit or independent complete Rust/Rattle build. Static counterexamples are explicitly not compiled test results. No VM was rented, unofficial executable installed, or GitHub repository modified.

**Recommendation:** fix the coherent job lifecycle first; repair the proof and release pipeline second; then add small proof-backed examples of the gaps. For a book named *Proven Code*, reproducible evidence is now the strongest possible selling point.
