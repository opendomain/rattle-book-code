# The print shop, twice

The same program in two languages, built in ten stages. Read and run it in order.

| Stage | Idea | Builds on |
| --- | --- | --- |
| 1 pages | subtract safely, then state the rule | — |
| 2 jobs | types, outcomes, errors | 1: `try_debit` |
| 3 ownership | moves, borrows, lifetimes | 2: `Job` |
| 4 ledger | state, invariants, cancel once | 1: `debit` |
| 5 reasoning | claims, loops, closures | 1, 2, 4 |
| 6 requests | retries charge once | 4: `Ledger` |
| 7 printer | refusals and unknown outcomes | 4 |
| 8 concurrency | threads, locks, async | 6 (Rust only) |
| 9 low level | raw pointers, C, speed | 1: `midpoint` |
| 10 shipping | macros, review, scripts | 1 |

A `== Title ==` comment marks where each of the book's 92 subjects appears.

## Rust (`rust-app/`)

    cargo run
    cargo test

## Rattle (`rattle-app/`)

**Never compiled or verified.** Expect errors on the first build.

1. In `rattle-app/`, run `scripts/setup.sh`. It clones the Rattle repository next to `rattle-app/`, as `../rattle`, at the pinned commit.
2. In your own copy set `proved = False` in `printshop/BUILD.bazel`, run `bazel build //printshop:printshop`, and fix what the compiler rejects. Then set it back to `True`.
3. Proofs are on by default. Only `max` has a hand proof, so expect unproved goals. Work through them stage by stage.
4. `scripts/check.sh` also requires the three packages under `broken/` to compile and then fail their proofs.

Separate packages hold code that cannot live in the main program: `dialect/`, `ffi/` and `broken/`.
SIMD is left out because its library path was not confirmed.
