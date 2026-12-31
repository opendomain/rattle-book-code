struct Halves(u32);

impl Iterator for Halves {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        let now = self.0;
        self.0 /= 2;
        Some(now)
    }
}

const SIZES: [u8; 3] = [1, 5, 25];

fn main() {
    println!("{:?}", Halves(100).collect::<Vec<_>>());
    println!("first even under 20: {:?}", Halves(100).find(|n| *n < 20 && n % 2 == 0));
    for (i, size) in SIZES.iter().enumerate().rev() {
        println!("pack {i}: {size}");
    }
    let mut left = 67u8;
    let used = SIZES.iter().rev().map(|&s| { let n = left / s; left %= s; (s, n) });
    println!("67 pages: {:?}", used.collect::<Vec<_>>());
}
