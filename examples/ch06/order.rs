// The same three refusals, tested in every order.
const MAX_JOB: i64 = 100;

type Test = (&'static str, fn(i64, i64) -> bool); // reason, balance and pages

fn admit_in(order: &[Test], balance: i64, pages: i64) -> Result<i64, &'static str> {
    for (reason, applies) in order {
        if applies(balance, pages) {
            return Err(reason);
        }
    }
    Ok(balance - pages)
}

fn main() {
    let empty: Test = ("Empty", |_, p| p == 0);
    let large: Test = ("TooLarge", |_, p| p > MAX_JOB);
    let short: Test = ("NoCredit", |b, p| p > b);
    let orders = [
        [empty, large, short],
        [empty, short, large],
        [large, empty, short],
        [large, short, empty],
        [short, empty, large],
        [short, large, empty],
    ];
    let pairs: Vec<(i64, i64)> = (0..256).flat_map(|b| (0..256).map(move |p| (b, p))).collect();
    let chosen = orders[0];
    for order in orders {
        let differ: Vec<_> = pairs
            .iter()
            .filter(|&&(b, p)| admit_in(&order, b, p) != admit_in(&chosen, b, p))
            .collect();
        let accepted = pairs.iter().filter(|&&(b, p)| admit_in(&order, b, p).is_ok()).count();
        let example = differ
            .first()
            .map_or(String::new(), |(b, p)| format!(", e.g. balance {b}, pages {p}"));
        let names = order.map(|(name, _)| name).join(" > ");
        println!("{names:32} accepts {accepted}, differs on {}{example}", differ.len());
    }
}
