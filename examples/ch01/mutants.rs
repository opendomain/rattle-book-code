// Break the debit function on purpose and see which checks notice.
type Debit = fn(i64, i64) -> i64;

fn main() {
    let mutants: [(&str, Debit); 5] = [
        ("pages < balance", |b, p| if p < b { b - p } else { b }),
        ("pages <= balance", |b, p| if p <= b { b - p } else { b }),
        ("pages > balance", |b, p| if p > b { b - p } else { b }),
        ("pages == balance", |b, p| if p == b { b - p } else { b }),
        ("pages != balance", |b, p| if p != b { b - p } else { b }),
    ];
    let typical = [(8, 3), (200, 40), (3, 4)];
    let expected = [5, 160, 3];
    let word = |passed| if passed { "pass" } else { "FAIL" };
    for (name, debit) in mutants {
        let typical_pass = typical.map(|(b, p)| debit(b, p)) == expected;
        let boundary_pass = debit(1, 1) == 0;
        let bad = (0..256)
            .flat_map(|b| (0..=b).map(move |p| (b, p)))
            .filter(|&(b, p)| debit(b, p) + p != b)
            .count();
        println!(
            "{name:18} typical: {}   boundary: {}   bad receipts: {bad:5}",
            word(typical_pass),
            word(boundary_pass)
        );
    }
}
