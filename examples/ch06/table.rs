// Do the clauses cover every input, and does any input fall under two of them?
#![allow(dead_code)] // this program uses only part of spec.rs
mod spec;
use spec::{CLAUSES, Clause};

fn audit(title: &str, clauses: &[Clause]) {
    let (mut gaps, mut overlaps) = (Vec::new(), Vec::new());
    for b in 0..256 {
        for p in 0..256 {
            let rows: Vec<_> =
                clauses.iter().filter(|c| (c.applies)(b, p)).map(|c| c.name).collect();
            if rows.is_empty() {
                gaps.push((b, p));
            }
            if rows.len() > 1 {
                overlaps.push((b, p, rows));
            }
        }
    }
    println!("{title}: {} gaps, {} overlaps", gaps.len(), overlaps.len());
    if let Some(gap) = gaps.first() {
        println!("    first gap (balance, pages): {gap:?}");
    }
    if let Some(overlap) = overlaps.first() {
        println!("    first overlap: {overlap:?}");
    }
}

fn main() {
    audit("the four clauses", &CLAUSES);

    let without_large: Vec<Clause> =
        CLAUSES.into_iter().filter(|c| c.name != "large").collect();
    audit("'large' forgotten", &without_large);

    let mut sloppy = CLAUSES;
    sloppy[3].applies = |b, p| b < p;
    audit("'short' without its guard", &sloppy);
}
