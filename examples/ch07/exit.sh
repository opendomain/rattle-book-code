here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
rustc --edition 2024 "$here/exit.rs" -o "$dir/charge"
for arg in 12 30 many; do
    "$dir/charge" "$arg" 2>&1
    echo "    exit status $?"
done
rm -r "$dir"
