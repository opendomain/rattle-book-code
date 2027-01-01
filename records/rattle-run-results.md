# Rattle test run, 31 December 2026 (Eastern time)

Server: Vultr, 16 vCPU, 64 GB, Ubuntu 24.04. Rattle commit 3237c1496bb7566637d2bacf51c67d8c984d4e56.

## Rebuilt compiler
Build time 2 h 15 min. SHA-256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`,
identical to the published build 3237c14-1. The build reported that stages 4 and 5 are equal.

## Original book code: 14 pass, 15 fail, with both compilers
Passed: rattle-hello, rattle-all-tests, rattle-compiler, rbe-rust, book-rust, intro/normalize,
Rattle by Example ch01_hello, ch02_marks, ch04_linear, ch04_structs, ch10_methods,
r2r-bubble-rust, r2r-bubble-rattle, r2r-libyaml-rust.

The first error of each failure was the same with both compilers:

| Package | First error |
| --- | --- |
| book ch02/debit, ch17/move_pages, ch20/running, intro/midpoint | goals that proofs/ doesn't answer |
| book ch02/debit_broken | expected to fail |
| book ch09/append | specs/Lib.antt:10, `refl` does not prove the goal |
| book ch13/prefix | proofs/Invariants.antt:15, `.now` on a list |
| book ch14/totals, ch14/report | specs/Lib.antt:6, `[]` not imported |
| by Example ch02/invariant, ch02/prove, ch02/requires, ch18/panic | goals that proofs/ doesn't answer |
| by Example ch13/rattle-marks | hyphen in crate name |
| printshop | `IntoIter` has no `destroy_empty` |

## Fixed code (published compiler only, which is identical to the rebuilt one)
- All Rattle by Example packages pass.
- All main book chapter packages pass; debit_broken fails as intended.
- Print shop compiles, passes its test and runs with proofs off. Its proofs are not complete.
- Not tested: `broken/` controls, checkpoint snapshots, the `blood-*` and `verified-*` repos.

## 2027-01-01 — later audit baseline

[Run 53114686992](https://github.com/opendomain/rattle-book-code/actions/runs/53114686992) reported 56 passing roles, including ten checkpoint builds and the shared CLI stdout comparison. The results above are historical, not current proof evidence. The revised evidence schema deliberately invalidates these records; a fresh run is required for the revised application and additional checkpoint test/run targets.
