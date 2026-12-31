#!/bin/sh
# TEMPORARY, proofs off: compile, test and run only. Revert before merging.
bazel test --test_output=errors //printshop/... && bazel run //printshop:printshop
