// Which wrong versions of debit does each contract let through?
type Debit = fn(i32, i32) -> i32;
type Contract = fn(i32, i32, i32) -> bool; // balance, pages, result

fn main() {
    // p ≤ b is required
    let calls: Vec<(i32, i32)> =
        (0..12).flat_map(|b| (0..=b).map(move |p| (b, p))).collect();
    let mutants: [(&str, Debit); 6] = [
        ("correct", |b, p| b - p),
        ("take all", |_, _| 0),
        ("take nothing", |b, _| b),
        ("off by one", |b, p| if b > p { b - p - 1 } else { 0 }),
        ("double", |b, p| if b >= 2 * p { b - 2 * p } else { 0 }),
        ("swapped", |_, p| p),
    ];
    let contracts: [(&str, Contract); 4] = [
        ("result ≤ b", |b, _, r| r <= b),
        ("lower if p > 0", |b, p, r| r <= b && (p == 0 || r < b)),
        ("result + p ≤ b", |b, p, r| r + p <= b),
        ("result + p ≡ b", |b, p, r| r + p == b),
    ];
    print!("{:18}", "");
    for (name, _) in mutants {
        print!("{name:>14}");
    }
    println!();
    for (name, clause) in contracts {
        print!("{name:18}");
        for (_, f) in mutants {
            let passes = calls.iter().all(|&(b, p)| clause(b, p, f(b, p)));
            print!("{:>14}", if passes { "passes" } else { "-" });
        }
        println!();
    }
}
