// How often does a random search find a precondition that is one character too strict?
fn allows(pages: u8, balance: u8) -> bool {
    pages < balance // the precondition under test
}

fn refused_wrongly(pages: u8, balance: u8) -> bool {
    pages <= balance && !allows(pages, balance)
}

/// A small seeded generator (SplitMix64), so that every run draws the same cases.
struct Random(u64);

impl Random {
    fn byte(&mut self) -> u8 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z >> 56) as u8
    }
}

fn random_search(trials: u32, seed: u64) -> Option<u32> {
    let mut random = Random(seed.wrapping_mul(0x1000_0000_01B3)); // spread the seeds apart
    (1..=trials).find(|_| {
        let (balance, pages) = (random.byte(), random.byte());
        refused_wrongly(pages, balance)
    })
}

fn main() {
    let hits = (0..1000).filter(|&seed| random_search(100, seed).is_some()).count();
    println!("random, 100 tries: found the fault in {hits} of 1000 runs");

    let edges = [0, 1, 254, 255];
    let pairs: Vec<(u8, u8)> = edges.iter().flat_map(|&b| edges.iter().map(move |&p| (p, b))).collect();
    let exposed = pairs.iter().filter(|&&(p, b)| refused_wrongly(p, b)).count();
    println!("edge values: {exposed} of {} pairs expose it", pairs.len());
}
