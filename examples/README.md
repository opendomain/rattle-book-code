# What to run for each chapter

This file is generated from the book, so do not edit it. Run the commands from the top folder of the repository.
Shell examples write files, so their commands run them in an empty folder.

**Quick check, Rust only:** `cargo test` in `printshop/rust-app`.

"What should happen" for a Rattle target is the intent of the file, not a record of a run. For what has
been run with Rattle, see `records/rattle-run-results.md`.

**Quick check, Rattle (needs the compiler; see Chapter 3):** the first command below must build and the
second must be rejected.

```sh
bazel build //examples/ch02/debit:debit
bazel build //examples/ch02/debit_broken:debit_broken
```

**Full check, Rattle:** `python3 tools/verify.py` builds, tests and proves every Rattle target.
It exits nonzero if any observed outcome differs from its expected role.

## Introduction: Why Rattle

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/intro/midpoint` | `bazel build //examples/intro/midpoint:midpoint` | builds with its proofs |
| `examples/intro/normalize` | `bazel build //examples/intro/normalize:normalize` | builds with its proofs |

## Quick start: a proof that fails, then passes

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch02/debit_broken` | `bazel build //examples/ch02/debit_broken:debit_broken` | rejected at the proof |
| `examples/ch02/debit` | `bazel build //examples/ch02/debit:debit` | builds with its proofs |

## Chapter 1: The last page is free

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch01/comfortable.rs` | `rustc --edition 2024 --test examples/ch01/comfortable.rs -o /tmp/t && /tmp/t` | tests pass |
| `examples/ch01/boundary.rs` | `rustc --edition 2024 --test examples/ch01/boundary.rs -o /tmp/t && /tmp/t` | a test fails, on purpose |
| `examples/ch01/rules.rs` | `rustc --edition 2024 examples/ch01/rules.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch01/wrapping.rs` | `rustc --edition 2024 examples/ch01/wrapping.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch01/receipt.rs` | `rustc --edition 2024 examples/ch01/receipt.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch01/overdraw.rs` | `rustc --edition 2024 examples/ch01/overdraw.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch01/choices.rs` | `rustc --edition 2024 examples/ch01/choices.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 2: A promise at the call site

Print shop starting point: `cd printshop/checkpoints/stage01/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage01/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch02/debit` | `bazel build //examples/ch02/debit:debit` | builds with its proofs |
| `examples/ch02/boundary.rs` | `rustc --edition 2024 examples/ch02/boundary.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch02/promises.rs` | `rustc --edition 2024 examples/ch02/promises.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch02/debug_assert.rs` | `rustc --edition 2024 examples/ch02/debug_assert.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch02/token.rs` | `rustc --edition 2024 examples/ch02/token.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch02/callers.rs` | `rustc --edition 2024 examples/ch02/callers.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch02/caller` | `bazel build //examples/ch02/caller:caller` | builds with its proofs |
| `examples/ch02/caller_weak` | `bazel build //examples/ch02/caller_weak:caller_weak` | rejected at the proof |
| `examples/ch02/matrix.rs` | `rustc --edition 2024 examples/ch02/matrix.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 3: The first checked build

Print shop starting point: `cd printshop/checkpoints/stage01/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage01/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch02/debit` | `bazel build //examples/ch02/debit:debit` | builds with its proofs |
| `examples/ch03/stale.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch03/stale.sh")` | prints what the chapter shows |
| `examples/ch03/pipes.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch03/pipes.sh")` | prints what the chapter shows |
| `examples/ch03/inverted.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch03/inverted.sh")` | prints what the chapter shows |
| `examples/ch03/switches.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch03/switches.sh")` | prints what the chapter shows |
| `examples/ch03/gate.rs` | `rustc --edition 2024 examples/ch03/gate.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 4: Reading a proof goal

Print shop starting point: `cd printshop/checkpoints/stage01/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage01/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch04/toygoals.rs` | `rustc --edition 2024 examples/ch04/toygoals.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/goals.rs` | none | part of another file |
| `examples/ch04/needed.rs` | `rustc --edition 2024 examples/ch04/needed.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/subtraction.rs` | `rustc --edition 2024 examples/ch04/subtraction.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/refusals.rs` | `rustc --edition 2024 examples/ch04/refusals.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/candidates.rs` | `rustc --edition 2024 examples/ch04/candidates.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/vacuous.rs` | `rustc --edition 2024 examples/ch04/vacuous.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/quote.rs` | `rustc --edition 2024 examples/ch04/quote.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/sampling.rs` | `rustc --edition 2024 examples/ch04/sampling.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch04/hole` | `bazel build //examples/ch04/hole:hole` | rejected by the compiler |
| `examples/ch04/drill.rs` | `rustc --edition 2024 examples/ch04/drill.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 5: The Rust you need

Print shop starting point: `cd printshop/checkpoints/stage01/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage01/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch05/values.rs` | `rustc --edition 2024 examples/ch05/values.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/numbers.rs` | `rustc --edition 2024 examples/ch05/numbers.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/closures.rs` | `rustc --edition 2024 examples/ch05/closures.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/variables.rs` | `rustc --edition 2024 examples/ch05/variables.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/shapes.rs` | `rustc --edition 2024 examples/ch05/shapes.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/missing.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch05/missing.sh")` | prints what the chapter shows |
| `examples/ch05/messages.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch05/messages.sh")` | prints what the chapter shows |
| `examples/ch05/newtype.rs` | `rustc --edition 2024 examples/ch05/newtype.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/methods.rs` | `rustc --edition 2024 examples/ch05/methods.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/patterns.rs` | `rustc --edition 2024 examples/ch05/patterns.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/traits.rs` | `rustc --edition 2024 examples/ch05/traits.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/order.rs` | `rustc --edition 2024 examples/ch05/order.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/bounded.rs` | `rustc --edition 2024 examples/ch05/bounded.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/signatures.rs` | `rustc --edition 2024 examples/ch05/signatures.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/objects.rs` | `rustc --edition 2024 examples/ch05/objects.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/advanced.rs` | `rustc --edition 2024 examples/ch05/advanced.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/text.rs` | `rustc --edition 2024 examples/ch05/text.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/sorting.rs` | `rustc --edition 2024 examples/ch05/sorting.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/tally.rs` | `rustc --edition 2024 examples/ch05/tally.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/collections.rs` | `rustc --edition 2024 examples/ch05/collections.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/queue.rs` | `rustc --edition 2024 examples/ch05/queue.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/steps.rs` | `rustc --edition 2024 examples/ch05/steps.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/edges` | `bazel build //examples/ch05/edges:edges` | builds with its proofs |
| `examples/ch05/constants` | `bazel build //examples/ch05/constants:constants` | builds with its proofs |
| `examples/ch05/bands.rs` | `rustc --edition 2024 examples/ch05/bands.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch05/reasons.rs` | `rustc --edition 2024 examples/ch05/reasons.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 6: Admission is a decision

Print shop starting point: `cd printshop/checkpoints/stage02/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage02/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch06/order.rs` | `rustc --edition 2024 examples/ch06/order.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/reasons.rs` | `rustc --edition 2024 examples/ch06/reasons.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/jobsize.rs` | `rustc --edition 2024 examples/ch06/jobsize.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/spec.rs` | none | part of another file |
| `examples/ch06/table.rs` | `rustc --edition 2024 examples/ch06/table.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/villains.rs` | `rustc --edition 2024 examples/ch06/villains.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/weak.rs` | `rustc --edition 2024 examples/ch06/weak.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/properties.rs` | `rustc --edition 2024 examples/ch06/properties.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/mutants.rs` | `rustc --edition 2024 examples/ch06/mutants.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/table_test.rs` | `rustc --edition 2024 --test examples/ch06/table_test.rs -o /tmp/t && /tmp/t` | tests pass |
| `examples/ch06/twice.rs` | `rustc --edition 2024 examples/ch06/twice.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch06/refund.rs` | `rustc --edition 2024 examples/ch06/refund.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 7: When jobs fail

Print shop starting point: `cd printshop/checkpoints/stage02/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage02/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch07/errors.rs` | `rustc --edition 2024 examples/ch07/errors.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/combinators.rs` | `rustc --edition 2024 examples/ch07/combinators.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/exit.rs` | `rustc --edition 2024 examples/ch07/exit.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch07/exit.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch07/exit.sh")` | prints what the chapter shows |
| `examples/ch07/question.rs` | `rustc --edition 2024 examples/ch07/question.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/guard.rs` | `rustc --edition 2024 examples/ch07/guard.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch07/abort.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch07/abort.sh")` | prints what the chapter shows |
| `examples/ch07/poison.rs` | `rustc --edition 2024 examples/ch07/poison.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/marks.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch07/marks.sh")` | prints what the chapter shows |
| `examples/ch07/bounds` | `bazel build //examples/ch07/bounds:bounds` | builds with its proofs |
| `examples/ch07/bounds_broken` | `bazel build //examples/ch07/bounds_broken:bounds_broken` | rejected at the proof |
| `examples/ch07/fallible` | `bazel build //examples/ch07/fallible:fallible` | builds with its proofs |
| `examples/ch07/partial.rs` | `rustc --edition 2024 examples/ch07/partial.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/inject.rs` | `rustc --edition 2024 examples/ch07/inject.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/twofail.rs` | `rustc --edition 2024 examples/ch07/twofail.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/states.rs` | `rustc --edition 2024 examples/ch07/states.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/twice.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch07/twice.sh")` | prints what the chapter shows |
| `examples/ch07/crash.rs` | `rustc --edition 2024 examples/ch07/crash.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/timeout.rs` | `rustc --edition 2024 examples/ch07/timeout.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/recover.rs` | `rustc --edition 2024 examples/ch07/recover.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/explore.rs` | `rustc --edition 2024 examples/ch07/explore.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch07/explore2.rs` | `rustc --edition 2024 examples/ch07/explore2.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 8: Who owns a job?

Print shop starting point: `cd printshop/checkpoints/stage02/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage02/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch08/invalid.rs` | `rustc --edition 2024 examples/ch08/invalid.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/retain.rs` | `rustc --edition 2024 examples/ch08/retain.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/moves.rs` | `rustc --edition 2024 examples/ch08/moves.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/iterate.rs` | `rustc --edition 2024 examples/ch08/iterate.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/full.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch08/full.sh")` | prints what the chapter shows |
| `examples/ch08/errors.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch08/errors.sh")` | prints what the chapter shows |
| `examples/ch08/borrow.rs` | `rustc --edition 2024 examples/ch08/borrow.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/method.rs` | `rustc --edition 2024 examples/ch08/method.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/method.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch08/method.sh")` | prints what the chapter shows |
| `examples/ch08/shared.rs` | `rustc --edition 2024 examples/ch08/shared.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/slot.rs` | `rustc --edition 2024 examples/ch08/slot.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/elision.rs` | `rustc --edition 2024 examples/ch09/elision.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/lifetimes.rs` | `rustc --edition 2024 examples/ch08/lifetimes.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/handles.rs` | `rustc --edition 2024 examples/ch08/handles.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/pointers.rs` | `rustc --edition 2024 examples/ch08/pointers.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/utf8.rs` | `rustc --edition 2024 examples/ch08/utf8.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/leak.rs` | `rustc --edition 2024 examples/ch08/leak.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/slots` | `bazel build //examples/ch08/slots:slots` | builds with its proofs |
| `examples/ch08/ticket` | `bazel build //examples/ch08/ticket:ticket` | builds with its proofs |
| `examples/ch08/ticket_broken` | `bazel build //examples/ch08/ticket_broken:ticket_broken` | rejected by the compiler |
| `examples/ch08/thread.rs` | `rustc --edition 2024 examples/ch08/thread.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/guard.rs` | `rustc --edition 2024 examples/ch08/guard.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch08/events.rs` | `rustc --edition 2024 examples/ch08/events.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 9: Just enough AnTT

Print shop starting point: `cd printshop/checkpoints/stage03/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage03/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch09/defs.rs` | none | part of another file |
| `examples/ch09/unfold.rs` | `rustc --edition 2024 examples/ch09/unfold.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/logic.rs` | `rustc --edition 2024 examples/ch09/logic.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/wrong.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch09/wrong.sh")` | prints what the chapter shows |
| `examples/ch09/cheat.rs` | `rustc --edition 2024 examples/ch09/cheat.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/induction.rs` | `rustc --edition 2024 examples/ch09/induction.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/lemmas.rs` | `rustc --edition 2024 examples/ch09/lemmas.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/two_queues.rs` | `rustc --edition 2024 examples/ch09/two_queues.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch09/append` | `bazel build //examples/ch09/append:append` | builds with its proofs |

## Chapter 10: Reserving pages

Print shop starting point: `cd printshop/checkpoints/stage03/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage03/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch10/overbook.rs` | `rustc --edition 2024 examples/ch10/overbook.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch10/conserve.rs` | `rustc --edition 2024 examples/ch10/conserve.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch10/midway.rs` | `rustc --edition 2024 examples/ch10/midway.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch10/reach.rs` | `rustc --edition 2024 examples/ch10/reach.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch10/model.rs` | `rustc --edition 2024 examples/ch10/model.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch10/countdown` | `bazel build //examples/ch10/countdown:countdown` | builds with its proofs |

## Chapter 11: Cancel once

Print shop starting point: `cd printshop/checkpoints/stage04/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage04/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch11/slack.rs` | `rustc --edition 2024 examples/ch11/slack.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch11/press.rs` | `rustc --edition 2024 examples/ch11/press.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch11/two_values.rs` | `rustc --edition 2024 examples/ch11/two_values.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch11/frame.rs` | `rustc --edition 2024 examples/ch11/frame.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 12: Designing contracts people can trust

Print shop starting point: `cd printshop/checkpoints/stage04/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage04/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch12/mutants.rs` | `rustc --edition 2024 examples/ch12/mutants.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch12/sorting.rs` | `rustc --edition 2024 examples/ch12/sorting.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch12/admitted.rs` | `rustc --edition 2024 examples/ch12/admitted.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch12/odd.rs` | `rustc --edition 2024 examples/ch12/odd.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch12/cards` | `bazel build //examples/ch12/cards:cards` | builds with its proofs |
| `examples/ch12/hostile` | `bazel build //examples/ch12/hostile:hostile` | rejected at the proof |
| `examples/ch12/clause_math.rs` | `rustc --edition 2024 examples/ch12/clause_math.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 13: Walking the queue

Print shop starting point: `cd printshop/checkpoints/stage05/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage05/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch13/closures.rs` | `rustc --edition 2024 examples/ch13/closures.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/inductive.rs` | `rustc --edition 2024 examples/ch13/inductive.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/measure.rs` | `rustc --edition 2024 examples/ch13/measure.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/recurse` | `bazel build //examples/ch13/recurse:recurse` | builds with its proofs |
| `examples/ch13/ends.rs` | `rustc --edition 2024 examples/ch13/ends.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/adapters.rs` | `rustc --edition 2024 examples/ch13/adapters.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/prefix.rs` | `rustc --edition 2024 examples/ch13/prefix.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch13/prefix` | `bazel build //examples/ch13/prefix:prefix` | builds with its proofs |

## Chapter 14: Crates and reusable proofs

Print shop starting point: `cd printshop/checkpoints/stage05/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage05/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch14/modules.rs` | `rustc --edition 2024 examples/ch14/modules.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch14/workspace.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch14/workspace.sh")` | prints what the chapter shows |
| `examples/ch14/totals` | `bazel build //examples/ch14/totals:totals` | builds with its proofs |
| `examples/ch14/report` | `bazel build //examples/ch14/report:report` | builds with its proofs |
| `examples/ch14/exceptions.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch14/exceptions.sh")` | runs |
| `examples/ch14/mixed/src/old.rs` | `rustc --edition 2024 --test examples/ch14/mixed/src/old.rs -o /tmp/t` | compiles |
| `examples/ch14/mixed` | `bazel build //examples/ch14/mixed:mixed` | builds with its proofs |
| `examples/ch14/trust.rs` | `rustc --edition 2024 examples/ch14/trust.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch14/negative.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch14/negative.sh")` | prints what the chapter shows |

## Chapter 15: The retry problem

Print shop starting point: `cd printshop/checkpoints/stage05/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage05/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch15/policies.rs` | `rustc --edition 2024 examples/ch15/policies.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch15/repeat_pre.rs` | `rustc --edition 2024 examples/ch15/repeat_pre.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch15/crash.rs` | `rustc --edition 2024 examples/ch15/crash.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch15/race.rs` | `rustc --edition 2024 examples/ch15/race.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 16: The printer goes offline

Print shop starting point: `cd printshop/checkpoints/stage06/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage06/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch16/shell.rs` | `rustc --edition 2024 examples/ch16/shell.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/server.rs` | `rustc --edition 2024 examples/ch16/server.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/bounded.rs` | `rustc --edition 2024 examples/ch16/bounded.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/wire.rs` | `rustc --edition 2024 examples/ch16/wire.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/frugal` | `bazel build //examples/ch16/frugal:frugal` | builds with its proofs |
| `examples/ch16/late.rs` | `rustc --edition 2024 examples/ch16/late.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/strategies.rs` | `rustc --edition 2024 examples/ch16/strategies.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch16/resolve.rs` | `rustc --edition 2024 examples/ch16/resolve.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 17: Threads and async

Print shop starting point: `cd printshop/checkpoints/stage07/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage07/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch17/channels.rs` | `rustc --edition 2024 examples/ch17/channels.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/futures.rs` | `rustc --edition 2024 examples/ch17/futures.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/oversell.rs` | `rustc --edition 2024 examples/ch17/oversell.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/rejected.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch17/rejected.sh")` | prints what the chapter shows |
| `examples/ch17/orders.rs` | `rustc --edition 2024 examples/ch17/orders.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/deadlock.rs` | `rustc --edition 2024 examples/ch17/deadlock.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/halfway.rs` | `rustc --edition 2024 examples/ch17/halfway.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/nested` | `bazel build //examples/ch17/nested:nested` | builds with its proofs |
| `examples/ch17/cancel` | `bazel build //examples/ch17/cancel:cancel` | builds with its proofs |
| `examples/ch17/channel` | `bazel build //examples/ch17/channel:channel` | builds with its proofs |
| `examples/ch17/transfer.rs` | `rustc --edition 2024 examples/ch17/transfer.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch17/move_pages` | `bazel build //examples/ch17/move_pages:move_pages` | builds with its proofs |

## Chapter 18: Unsafe code and foreign calls

Print shop starting point: `cd printshop/checkpoints/stage08/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage08/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch18/unsafe_audit.rs` | `rustc --edition 2024 examples/ch18/unsafe_audit.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch18/block` | `bazel build //examples/ch18/block:block` | builds with its proofs |
| `examples/ch18/boundary.rs` | `rustc --edition 2024 examples/ch18/boundary.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch18/almost.rs` | `rustc --edition 2024 examples/ch18/almost.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 19: Proving by hand

Print shop starting point: `cd printshop/checkpoints/stage09/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage09/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch19/separate.rs` | `rustc --edition 2024 examples/ch19/separate.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch19/ownership.rs` | `rustc --edition 2024 examples/ch19/ownership.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch19/preserve.rs` | `rustc --edition 2024 examples/ch19/preserve.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch19/twoatomics.rs` | `rustc --edition 2024 examples/ch19/twoatomics.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch19/swap.rs` | `rustc --edition 2024 examples/ch19/swap.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 20: Performance

Print shop starting point: `cd printshop/checkpoints/stage09/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage09/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch20/cost.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch20/cost.sh")` | runs |
| `examples/ch20/depth.rs` | `rustc --edition 2024 examples/ch20/depth.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch20/lanes` | `bazel build //examples/ch20/lanes:lanes` | builds with its proofs |
| `examples/ch20/assembly` | `bazel build //examples/ch20/assembly:assembly` | builds with its proofs |
| `examples/ch20/running.rs` | `rustc --edition 2024 examples/ch20/running.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch20/running` | `bazel build //examples/ch20/running:running` | builds with its proofs |

## Chapter 21: Tests alongside proofs

Print shop starting point: `cd printshop/checkpoints/stage09/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage09/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch21/chance.rs` | `rustc --edition 2024 examples/ch21/chance.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch21/mutate.rs` | none | part of another file |
| `examples/ch21/before.rs` | `rustc --edition 2024 examples/ch21/before.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch21/after.rs` | `rustc --edition 2024 examples/ch21/after.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch21/organized.rs` | `rustc --edition 2024 --test examples/ch21/organized.rs -o /tmp/t` | compiles |

## Chapter 22: Shipping the evidence

Print shop starting point: `cd printshop/checkpoints/stage09/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage09/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch22/manifest.rs` | none | part of another file |
| `examples/ch22/tamper.rs` | `rustc --edition 2024 examples/ch22/tamper.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch22/flags.rs` | `rustc --edition 2024 examples/ch22/flags.rs -o /tmp/x && /tmp/x` | compiles |
| `examples/ch22/flags.sh` | `(cd "$(mktemp -d)" && sh "$OLDPWD/examples/ch22/flags.sh")` | prints what the chapter shows |
| `examples/ch22/claims.rs` | `rustc --edition 2024 examples/ch22/claims.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Chapter 23: Working with AI assistants

Print shop starting point: `cd printshop/checkpoints/stage10/rust && cargo test && cargo run` and `cd printshop/checkpoints/stage10/rattle-app && bazel test //printshop:printshop_test && bazel run //printshop:printshop`

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch23/guard.rs` | none | part of another file |
| `examples/ch23/shortcut.rs` | `rustc --edition 2024 examples/ch23/shortcut.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch23/evade.rs` | `rustc --edition 2024 examples/ch23/evade.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Appendix A: Windows setup

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/appendix/protocol.rs` | `rustc --edition 2024 examples/appendix/protocol.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Appendix E: Macros

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/appendix/macros.rs` | `rustc --edition 2024 examples/appendix/macros.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Appendix F: Experiments for Chapter 1

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch01/week.rs` | `rustc --edition 2024 examples/ch01/week.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch01/mutants.rs` | `rustc --edition 2024 examples/ch01/mutants.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch01/sampling.rs` | `rustc --edition 2024 examples/ch01/sampling.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Appendix G: Experiments for Chapter 2

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/ch02/clauses.rs` | `rustc --edition 2024 examples/ch02/clauses.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch02/debit_broken` | `bazel build //examples/ch02/debit_broken:debit_broken` | rejected at the proof |
| `examples/ch02/fee.rs` | `rustc --edition 2024 examples/ch02/fee.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/ch02/midpoint.rs` | `rustc --edition 2024 examples/ch02/midpoint.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |

## Appendix J: Operations and testing

| Path | Command | What should happen |
| --- | --- | --- |
| `examples/appendix/ops_retry.rs` | `rustc --edition 2024 examples/appendix/ops_retry.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_cleanup.rs` | `rustc --edition 2024 examples/appendix/ops_cleanup.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_capability.rs` | `rustc --edition 2024 examples/appendix/ops_capability.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_redact.rs` | `rustc --edition 2024 examples/appendix/ops_redact.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_shrink.rs` | `rustc --edition 2024 examples/appendix/ops_shrink.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_interleave.rs` | `rustc --edition 2024 examples/appendix/ops_interleave.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
| `examples/appendix/ops_powerloss.rs` | `rustc --edition 2024 examples/appendix/ops_powerloss.rs -o /tmp/x && /tmp/x` | prints what the chapter shows |
