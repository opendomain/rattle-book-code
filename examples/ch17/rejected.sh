# What the Rust compiler says to two threads that share a plain mutable balance.
cat > shared.rs <<'RS'
fn main() {
    let mut balance = 5u8;
    std::thread::scope(|s| {
        s.spawn(|| balance -= 4);
        s.spawn(|| balance -= 4);
    });
}
RS
rustc --edition 2024 shared.rs 2>&1 | grep -E '^error|second borrow|first borrow'
