dir=$(mktemp -d)
cat > "$dir/m.rs" <<'RS'
fn depth(n: u64) -> u64 { let pad = [n; 64]; if n == 0 { 0 } else { depth(n - 1) + pad[0] } }
fn main() { println!("{}", depth(u64::MAX)); }
RS
rustc --edition 2024 "$dir/m.rs" -o "$dir/m" 2>/dev/null
"$dir/m" > "$dir/out" 2>&1
echo "exit status: $?"
grep -o 'has overflowed its stack' "$dir/out"
rm -r "$dir"
