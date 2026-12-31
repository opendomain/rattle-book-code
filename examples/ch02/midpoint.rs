// "Between the ends" is weaker than "in the middle".
fn middle(low: i64, high: i64) -> i64 {
    low + (high - low) / 2
}

fn lower(low: i64, _high: i64) -> i64 {
    low
}

fn upper(_low: i64, high: i64) -> i64 {
    high
}

fn main() {
    let pairs: Vec<(i64, i64)> = (0..256).flat_map(|a| (a..256).map(move |b| (a, b))).collect();
    let bodies: [(&str, fn(i64, i64) -> i64); 3] =
        [("middle", middle), ("lower", lower), ("upper", upper)];
    for (name, body) in bodies {
        let between = pairs.iter().all(|&(a, b)| (a..=b).contains(&body(a, b)));
        let halves = pairs.iter().all(|&(a, b)| {
            let gap = (b - body(a, b)) - (body(a, b) - a);
            (0..=1).contains(&gap)
        });
        println!("{name:6}  between: {between:<5}  in the middle: {halves}");
    }
}
