dir=$(mktemp -d)
try() {
    printf '%s\n' "$2" > "$dir/m.rs"
    echo "== $1"
    rustc --edition 2024 "$dir/m.rs" -o "$dir/m" 2>&1 | grep -E '^error\[|^ += help|^help:' | head -3
}
try "assign twice"   'fn main() { let total = 0; total += 5; println!("{total}"); }'
try "stray semicolon" 'fn double(x: u8) -> u8 { x * 2; } fn main() { double(1); }'
try "missing bound"  'fn max<T>(a: T, b: T) -> T { if a > b { a } else { b } } fn main() { max(1, 2); }'
try "mixed widths"   'fn main() { let a: u8 = 1; let b: u32 = 2; println!("{}", a + b); }'
rm -r "$dir"
