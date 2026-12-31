// Generic recursion through types: Grid<T> calls itself with Pair<T>, one level
// deeper each time. Halving a batch by pairing neighbours nests the element type
// once per halving.
fn deepest_type(mut items: u64) -> u32 {
    let mut depth = 0;
    while items > 1 {
        items = items.div_ceil(2);
        depth += 1;
    }
    depth
}

/// 1000000 as "1,000,000".
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn main() {
    for items in [10, 1_000, 1_000_000, 1_000_000_000_000] {
        println!(
            "pairing {:>14} items: {:3} levels of Pair<Pair<...>>",
            grouped(items),
            deepest_type(items)
        );
    }
    println!("a recursion that nests once per item reaches 128 levels at 128 items");
}
