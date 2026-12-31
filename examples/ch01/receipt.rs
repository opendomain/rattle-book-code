// Check two rules against every admitted case, for three versions of debit.
fn original(balance: i64, pages: i64) -> i64 {
    if pages < balance { balance - pages } else { balance }
}

fn take_everything(_balance: i64, _pages: i64) -> i64 {
    0
}

fn corrected(balance: i64, pages: i64) -> i64 {
    balance - pages
}

fn main() {
    let versions: [(&str, fn(i64, i64) -> i64); 3] = [
        ("original", original),
        ("take_everything", take_everything),
        ("corrected", corrected),
    ];
    for (name, debit) in versions {
        let (mut cases, mut increases, mut bad_receipts) = (0, 0, 0);
        let mut first = None;
        for balance in 0..256 {
            for pages in 0..=balance {
                let after = debit(balance, pages);
                cases += 1;
                if after > balance {
                    increases += 1;
                }
                if after + pages != balance {
                    bad_receipts += 1;
                    first = first.or(Some((balance, pages, after)));
                }
            }
        }
        let first = first.map_or("None".to_string(), |case| format!("{case:?}"));
        println!("{name} {cases} {increases} {bad_receipts} {first}");
    }
}
