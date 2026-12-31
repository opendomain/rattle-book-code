# Build a good program, break its source, build again, and see what is left.
printf 'fn main() { println!("receipt ok"); }\n' > billing.rs
rustc billing.rs && echo "first build: exit $?"
printf 'fn main() { println!("receipt ok") oops }\n' > billing.rs
rustc billing.rs 2>/dev/null
echo "second build: exit $?"
echo "running whatever is there:"
./billing
