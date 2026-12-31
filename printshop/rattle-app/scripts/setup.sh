#!/bin/sh
# == Installing and bootstrapping ==   == WSL2 setup ==
# Run inside x86-64 Linux (on Windows: wsl --install -d Ubuntu).
# The first build takes hours; see the repository's README for memory and disk needs.
set -eu
cd "$(dirname "$0")/.."
uname -m; nproc; free -g; df -h .
grep -q avx2 /proc/cpuinfo
[ -d ../rattle ] || git clone https://github.com/anthropics/rattle ../rattle
git -C ../rattle checkout "$(cat RATTLE_COMMIT)"

# Bazel does not build the compiler. It expects ../rattle/rattle/build/rattle, which takes hours to make.
# A compiler built from another commit is stale, so note which commit built it.
built=../rattle/rattle/build/commit
if [ ! -x ../rattle/rattle/build/rattle ] || [ "$(cat "$built" 2>/dev/null)" != "$(cat RATTLE_COMMIT)" ]; then
    rm -f ../rattle/rattle/build/rattle "$built"
    (cd ../rattle/antt && rustup target add x86_64-unknown-linux-musl)
    (cd ../rattle/rattle && ./bootstrap.sh)
    cp RATTLE_COMMIT "$built"
fi
