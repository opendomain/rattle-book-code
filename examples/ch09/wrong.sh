dir=$(mktemp -d)
cat > "$dir/w.rs" <<'RS'
fn swap_claim<P, Q>(p: P) -> Q { p }
fn main() {}
RS
rustc --edition 2024 "$dir/w.rs" -o "$dir/w" 2>&1 | grep -E '^error\['
rm -r "$dir"
