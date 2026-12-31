// Natural-number arithmetic as a clause reads it: subtraction stops at zero,
// and dividing by zero gives zero.
fn sub(a: u32, b: u32) -> u32 {
    a.saturating_sub(b)
}

fn div(a: u32, b: u32) -> u32 {
    a.checked_div(b).unwrap_or(0)
}

fn main() {
    let below = (0..256).all(|n| sub(n, 200) <= n);
    println!("n - 200 ≤ n      holds for every byte: {below}");
    let failure = (0..8)
        .flat_map(|a| (0..8).map(move |b| (a, b)))
        .find(|&(a, b)| sub(a, b) + b != a);
    if let Some(case) = failure {
        println!("a - b + b ≡ a    fails first at: {case:?}");
    }
    let bounded = (0..256).all(|t| (0..256).all(|j| div(t, j) <= t));
    println!("total / jobs ≤ total holds for every pair: {bounded}");
    println!("average of no jobs: {}", div(500, 0));
}
