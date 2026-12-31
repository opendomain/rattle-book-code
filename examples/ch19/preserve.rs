// An atomic's invariant has to survive the operation from EVERY value,
// including near the top. A 16-bit counter is small enough to try them all.
type Invariant = fn(u16) -> bool;

fn main() {
    let cases: [(&str, u16, Invariant); 3] = [
        ("always even, add 2", 2, |n| n % 2 == 0),
        ("multiple of 3, add 3", 3, |n| n % 3 == 0),
        ("multiple of 4, add 4", 4, |n| n % 4 == 0),
    ];
    for (name, step, invariant) in cases {
        let bad: Vec<u16> = (0..=u16::MAX)
            .filter(|&n| invariant(n) && !invariant(n.wrapping_add(step)))
            .take(3)
            .collect();
        let from = if bad.is_empty() { "no value".to_string() } else { format!("{bad:?}") };
        println!("{name:24} broken from: {from}");
    }
}
