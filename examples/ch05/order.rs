use std::cmp::Ordering;

#[derive(Debug, PartialEq)]
struct Score(u8);

// Treats scores within 5 of each other as equal.
fn roughly(a: &Score, b: &Score) -> Ordering {
    if a.0.abs_diff(b.0) <= 5 { Ordering::Equal } else { a.0.cmp(&b.0) }
}

fn main() {
    let (a, b, c) = (Score(10), Score(14), Score(18));
    println!("a ~ b: {:?}", roughly(&a, &b));
    println!("b ~ c: {:?}", roughly(&b, &c));
    println!("a ~ c: {:?}", roughly(&a, &c));
}
