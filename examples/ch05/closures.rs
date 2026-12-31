fn apply_to_all(pages: &[u8], f: impl Fn(u8) -> u32) -> u32 {
    pages.iter().map(|&p| f(p)).sum()
}

fn main() {
    let pages = [3u8, 12, 40];
    let rate = 5;
    let price = |p: u8| u32::from(p) * rate;           // reads `rate`
    println!("bill: {}", apply_to_all(&pages, price));

    let mut calls = 0;
    let mut counted = |p: u8| { calls += 1; p > 10 };   // changes `calls`
    let big = pages.iter().filter(|&&p| counted(p)).count();
    println!("big: {big}, calls: {calls}");

    let first = pages.iter().any(|&p| { println!("  looking at {p}"); p > 10 });
    println!("any over 10: {first}");

    let owner = String::from("Ada");
    let greet = move || format!("job ready for {owner}"); // takes `owner`
    println!("{}", greet());
}
