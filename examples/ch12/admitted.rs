// How much of the legitimate work does each precondition refuse?
type Precondition = fn(u32, u32) -> bool; // balance, pages

fn main() {
    let legit: Vec<(u32, u32)> = (0..256)
        .flat_map(|b| (0..256).map(move |p| (b, p)))
        .filter(|&(b, p)| p <= b)
        .collect();
    let preconditions: [(&str, Precondition); 6] = [
        ("p ≤ b", |b, p| p <= b),
        ("p < b", |b, p| p < b),
        ("0 < p and p ≤ b", |b, p| 0 < p && p <= b),
        ("p ≤ b and b < 255", |b, p| p <= b && b < 255),
        ("p ≤ b / 2", |b, p| p <= b / 2),
        ("b < p and p ≤ b", |b, p| b < p && p <= b),
    ];
    println!("{:20}{:>9}{:>9}  example of a refused call", "requires", "admitted", "refused");
    for (name, pre) in preconditions {
        let (ok, no): (Vec<_>, Vec<_>) = legit.iter().partition(|&&(b, p)| pre(b, p));
        let shown = no
            .last()
            .map_or("-".to_string(), |(b, p)| format!("balance {b}, pages {p}"));
        println!("{name:20}{:>9}{:>9}  {shown}", ok.len(), no.len());
    }
}
