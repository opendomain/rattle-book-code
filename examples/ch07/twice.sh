here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
sed 's/Ok(done) => done.settle(),/Ok(done) => { done.settle(); done.settle() }/' \
    "$here/states.rs" > "$dir/twice.rs"
rustc --edition 2024 "$dir/twice.rs" -o "$dir/twice" 2>&1 | grep -E '^error|value used here|value moved here'
rm -r "$dir"
