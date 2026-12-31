#!/bin/bash
# Disposable test server only. Watches the rattle-fixes branch of both code repos,
# builds the Rattle code whenever it changes, and writes results beside the run's logs.
set -u
W=$HOME/fix; R=$W/rattle; mkdir -p "$W"; cd "$W" || exit 1
web=$(ls -d "$HOME"/web/*/ | head -1); O=${web:-$W/}fix; mkdir -p "$O/logs"
say() { echo "$(date -u +%H:%M:%SZ) $*" >> "$O/state.txt"; }

if [ ! -x "$R/rattle/build/rattle" ]; then
    git clone -q https://github.com/anthropics/rattle.git "$R"
    git -C "$R" checkout -q 3237c1496bb7566637d2bacf51c67d8c984d4e56
    tar -xzf "$HOME"/download/rattle-3237c14-linux-x86_64.tar.gz rattle-3237c14-linux-x86_64/rattle/build
    mkdir -p "$R/rattle/build"; cp -r rattle-3237c14-linux-x86_64/rattle/build/. "$R/rattle/build/"
    git -C "$R" rev-parse HEAD > "$R/rattle/build/commit"
fi
echo "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0  $R/rattle/build/rattle" |
    sha256sum -c - || { say "compiler hash differs, stopping"; exit 1; }

run() {   # name, folder, command
    local n=$1 d=$2; shift 2
    if (cd "$d" && timeout 30m "$@") > "$O/logs/$n.log" 2>&1; then r=PASS; else r=FAIL; fi
    echo "$r $n" >> "$O/$repo.txt"
}

while true; do
    for repo in rattle-book-code rattle-by-example-code; do
        [ -d "$repo" ] || git clone -q "https://github.com/opendomain/$repo.git"
        git -C "$repo" fetch -q origin rattle-fixes || continue
        h=$(git -C "$repo" rev-parse FETCH_HEAD)
        [ "$h" = "$(cat "$repo.done" 2>/dev/null)" ] && continue
        git -C "$repo" checkout -q --force --detach "$h"
        say "$repo $h started"; : > "$O/$repo.txt"
        for p in $(cd "$repo" && find examples -name BUILD.bazel -printf '%h\n' | sort); do
            run "$repo-$(echo "$p" | tr / _)" "$W/$repo" bazel build "//$p/..."
        done
        if [ -d "$repo/printshop/rattle-app" ]; then
            ln -sfn "$R" "$repo/printshop/rattle"
            run printshop-build "$W/$repo/printshop/rattle-app" bazel build //printshop:printshop //dialect:dialect
            run printshop-check "$W/$repo/printshop/rattle-app" sh scripts/check.sh
        fi
        echo "$h" > "$repo.done"; say "$repo $h finished"
    done
    sleep 60
done
