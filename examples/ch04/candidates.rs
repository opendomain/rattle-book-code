// The goal is false: balance - pages can underflow. Which precondition repairs it?
type Rule = fn(i64, i64) -> bool; // balance, pages

fn main() {
    let safe: Rule = |b, p| p <= b;
    let candidates: [(&str, Rule); 5] = [
        ("pages <= balance", |b, p| p <= b),
        ("pages < balance", |b, p| p < b),
        ("balance > 0", |b, _| b > 0),
        ("pages == 0", |_, p| p == 0),
        ("pages < 0", |_, p| p < 0),
    ];
    let pairs: Vec<(i64, i64)> = (0..256).flat_map(|b| (0..256).map(move |p| (b, p))).collect();
    let needed = pairs.iter().filter(|&&(b, p)| safe(b, p)).count();
    for (text, rule) in candidates {
        let allowed: Vec<_> = pairs.iter().filter(|&&(b, p)| rule(b, p)).collect();
        let verdict = if allowed.is_empty() {
            "excludes every caller".to_string()
        } else if !allowed.iter().all(|&&(b, p)| safe(b, p)) {
            "not enough: still underflows".to_string()
        } else if allowed.len() < needed {
            format!("safe, but turns away {} good calls", needed - allowed.len())
        } else {
            "safe and turns away nothing".to_string()
        };
        println!("{text:18} {verdict}");
    }
}
