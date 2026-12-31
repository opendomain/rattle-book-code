// How often do random tests find a bug that only exact fits expose?
fn original(balance: i64, pages: i64) -> i64 {
    if pages < balance { balance - pages } else { balance }
}

/// A small seeded generator (SplitMix64), so that every run draws the same cases.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

fn main() {
    let admitted: Vec<(i64, i64)> = (0..256).flat_map(|b| (0..=b).map(move |p| (b, p))).collect();
    let right = |&(b, p): &(i64, i64)| original(b, p) + p == b;
    let bad = admitted.iter().filter(|case| !right(case)).count();
    println!("admitted cases: {}", admitted.len());
    println!("failing cases:  {bad}");

    let mut random = Random(1);
    let trials = 10_000;
    for tests in [10, 100, 500] {
        let mut missed = 0;
        for _ in 0..trials {
            if (0..tests).all(|_| right(&admitted[random.below(admitted.len())])) {
                missed += 1;
            }
        }
        let predicted = (1.0 - bad as f64 / admitted.len() as f64).powi(tests);
        let measured = f64::from(missed) / f64::from(trials);
        println!(
            "{tests:4} random tests miss the bug: {:5.1}% measured, {:5.1}% predicted",
            measured * 100.0,
            predicted * 100.0
        );
    }
    for bits in [8, 16, 32, 64] {
        let n = 2f64.powi(bits);
        println!("u{bits:<3} {:.3e} admitted cases", n * (n + 1.0) / 2.0);
    }
}
