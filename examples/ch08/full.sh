dir=$(mktemp -d)
cat > "$dir/q.rs" <<'RS'
fn main() {
    let mut queue = vec![String::from("report")];
    let first = &queue[0];
    queue.push(String::from("poster"));
    println!("{first}");
}
RS
(cd "$dir" && rustc --edition 2024 q.rs 2>&1 | sed -n '1,/^error: aborting/p' | grep -v '^error: aborting')
rm -r "$dir"
