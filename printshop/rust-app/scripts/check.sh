#!/bin/sh
# == Checks in CI ==           == Proving that checking ran ==
# == Reproducible demonstration ==   == Reuse and rechecking ==
set -eu
cd "$(dirname "$0")/.."
rustc --version                       # == Installing and bootstrapping ==
cargo test --quiet
cargo run --quiet --release
if grep -rn "proved = False" src; then exit 1; fi
