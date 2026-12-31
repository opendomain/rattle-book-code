use std::cmp::Ordering;

fn band(score: u8) -> u8 { score / 5 }

fn by_band(a: u8, b: u8) -> Ordering { band(a).cmp(&band(b)) }

fn main() {
    println!("14 and 10: {:?}", by_band(14, 10));
    println!("15 and 14: {:?}", by_band(15, 14));

    // Check transitivity of "equal" for every triple of bytes.
    let same = |a, b| by_band(a, b) == Ordering::Equal;
    let mut broken = 0;
    for a in 0..=255u8 {
        for b in (0..=255u8).filter(|&b| same(a, b)) {
            for c in 0..=255u8 {
                if same(b, c) && !same(a, c) { broken += 1; }
            }
        }
    }
    println!("triples that break transitivity: {broken}");
}
