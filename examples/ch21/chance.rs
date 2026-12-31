// How likely are random tests to meet the one kind of input that shows each bug?
fn chance(hits: u64, total: u64, tries: i32) -> f64 {
    1.0 - (1.0 - hits as f64 / total as f64).powi(tries)
}

fn main() {
    let overflowing = (0..256)
        .map(|b| (0..256).filter(|f| b + f > 255).count() as u64)
        .sum();
    let cases = [
        ("debit: wrong when pages == balance", 256, 256 * 256),
        ("fee: overflows when total > 255", overflowing, 256 * 256),
        ("abs: wrong for one 32-bit value", 1, 1 << 32),
    ];
    println!("{:38}{:>10}{:>8}{:>9}", "bug", "10 tries", "100", "10,000");
    for (name, hits, total) in cases {
        print!("{name:38}");
        for (tries, width) in [(10, 10), (100, 8), (10_000, 9)] {
            let percent = format!("{:.1}%", 100.0 * chance(hits, total, tries));
            print!("{percent:>width$}");
        }
        println!();
    }
}
