#!/bin/sh
# == Checks in CI ==   == Proving that checking ran ==   == Reproducible demonstration ==
set -eu
cd "$(dirname "$0")/.."
git -C ../rattle rev-parse HEAD
# Drop comments first, then look for every way of switching proofs off.
if sed 's/#.*//' printshop/BUILD.bazel | grep -nE '(proved|PROVED) *= *False|unproved'; then
    echo "STOP: nothing is being proved yet"; exit 1
fi
bazel build //printshop:printshop //dialect:dialect
# A control counts only if its code compiles and its proof then fails for the expected reason.
expect_rejected() {   # target, text that the failure must mention
    log=$(mktemp)
    if ! bazel build --output_groups=code "$1"; then
        echo "STOP: $1 is missing or does not compile, so it tests nothing"; exit 1
    fi
    if bazel build "$1" >"$log" 2>&1; then echo "STOP: $1 passed"; exit 1; fi
    if ! grep -qF -- "$2" "$log"; then cat "$log"; echo "STOP: $1 failed, but not on '$2'"; exit 1; fi
    rm -f "$log"
}
# The expected texts have not been seen in real compiler output yet. Adjust them after the first run.
expect_rejected //broken/debit:debit "available - pages"
expect_rejected //broken/shortcut:shortcut receipt
expect_rejected //broken/lazy:lazy accepted
expect_rejected //broken/midpoint:midpoint "args.low + args.high"
bazel test //printshop:printshop_test
bazel run //printshop:printshop
# == Reading the result ==   rattle expand printshop/src/main.rt --crate-name printshop --output expanded.rt
# == Reuse and rechecking ==   while editing: bazel run //printshop:printshop.dev
