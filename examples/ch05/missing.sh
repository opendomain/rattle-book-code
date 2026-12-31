dir=$(mktemp -d)
cat > "$dir/m.rs" <<'RS'
enum State { Queued, Printing, Cancelled, Paused }

fn label(s: State) -> &'static str {
    match s {
        State::Queued => "queued",
        State::Printing => "printing",
        State::Cancelled => "cancelled",
    }
}

fn main() {
    println!("{}", label(State::Paused));
}
RS
rustc --edition 2024 "$dir/m.rs" -o "$dir/m" 2>&1 | grep -E '^error|^ +\|.*\^' 
rm -r "$dir"
