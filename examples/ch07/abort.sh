here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
for mode in unwind abort; do
    rustc --edition 2024 -C panic=$mode "$here/guard.rs" -o "$dir/$mode" 2>/dev/null
    echo "== built with panic=$mode"
    "$dir/$mode" 2>/dev/null
    echo "exit status: $?"
done
rm -r "$dir"
