# Two packages in one workspace: a library with the rule, and a program that uses it.
set -eu
dir=$(mktemp -d)
cd "$dir"
mkdir -p ledger/src shop/src
printf '[workspace]\nmembers = ["ledger", "shop"]\nresolver = "3"\n' > Cargo.toml
printf '[package]\nname = "ledger"\nversion = "0.1.0"\nedition = "2024"\n' > ledger/Cargo.toml
printf '[package]\nname = "shop"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nledger = { path = "../ledger" }\n' > shop/Cargo.toml
echo 'pub fn debit(available: u8, pages: u8) -> Option<u8> { available.checked_sub(pages) }' > ledger/src/lib.rs
echo 'fn main() { println!("{:?}", ledger::debit(10, 4)); }' > shop/src/main.rs
cargo run --quiet --offline -p shop
# Add a fee of one page to the library. Cargo sees the change and rebuilds the program too.
echo 'pub fn debit(available: u8, pages: u8) -> Option<u8> { available.checked_sub(pages + 1) }' > ledger/src/lib.rs
cargo run --quiet --offline -p shop
grep -c '^name = ' Cargo.lock
rm -rf "$dir"
