// "and" versus the separating star, on a memory of three cells.
use std::collections::BTreeMap;

/// A memory, and also a claim: address to value.
type Cells = BTreeMap<u8, u8>;

fn holds(claim: &Cells, memory: &Cells) -> bool {
    claim.iter().all(|(address, value)| memory.get(address) == Some(value))
}

/// Ordinary "and": the claims may overlap.
fn both(p: &Cells, q: &Cells, memory: &Cells) -> bool {
    holds(p, memory) && holds(q, memory)
}

/// Separating: and they share no address.
fn star(p: &Cells, q: &Cells, memory: &Cells) -> bool {
    both(p, q, memory) && !p.keys().any(|address| q.contains_key(address))
}

fn main() {
    let memory = Cells::from([(0, 10), (1, 20), (2, 30)]);
    let p = Cells::from([(0, 10)]);
    for q in [Cells::from([(1, 20)]), Cells::from([(0, 10)])] {
        let mut after = memory.clone();
        after.insert(0, 99); // write through p
        println!(
            "p={p:?} q={q:?}: and={:5} star={:5} q still true after writing p: {}",
            both(&p, &q, &memory),
            star(&p, &q, &memory),
            holds(&q, &after)
        );
    }
}
