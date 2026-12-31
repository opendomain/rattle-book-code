dir=$(mktemp -d)
try() {
    { echo '#[derive(Debug)] struct Job { pages: u8 }'; echo '#[allow(unused)] fn consume(j: Job) {}'; echo "$2"; } > "$dir/m.rs"
    echo "== $1"
    rustc --edition 2024 "$dir/m.rs" -o "$dir/m" -A warnings 2>&1 | grep -E '^error\[' 
}
try "use after move"       'fn main() { let j = Job { pages: 1 }; consume(j); println!("{}", j.pages); }'
try "two writers"          'fn main() { let mut j = Job { pages: 1 }; let a = &mut j; let b = &mut j; a.pages += 1; b.pages += 1; }'
try "write while read"     'fn main() { let mut v = vec![1u8]; let first = &v[0]; v.push(2); println!("{first}"); }'
try "move while borrowed"  'fn main() { let j = Job { pages: 1 }; let r = &j; consume(j); println!("{}", r.pages); }'
try "assign while borrowed" 'fn main() { let mut n = 1; let r = &n; n = 2; println!("{r} {n}"); }'
try "return a local"       'fn f() -> &'"'"'static u8 { let p = 3; &p } fn main() { f(); }'
try "outlived"             'fn main() { let r; { let j = Job { pages: 1 }; r = &j; } println!("{}", r.pages); }'
try "move out of a borrow" 'struct Q { head: Job } fn main() { let q = Q { head: Job { pages: 1 } }; let r = &q; consume(r.head); }'
rm -r "$dir"
