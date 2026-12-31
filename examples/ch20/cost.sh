# Build the same program twice and run both.
here=$(dirname "$0")
rustc --edition 2024 "$here/cost.rs" -o dev
rustc --edition 2024 -C opt-level=3 "$here/cost.rs" -o release
echo "--- default build";   ./dev
echo "--- opt-level=3";     ./release
