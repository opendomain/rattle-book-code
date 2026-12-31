// Put four rules up against four versions of debit.
type Debit = fn(i64, i64) -> i64;
type Rule = fn(i64, i64, i64) -> bool; // balance, pages, result

fn original(balance: i64, pages: i64) -> i64 {
    if pages < balance { balance - pages } else { balance }
}

fn take_everything(_balance: i64, _pages: i64) -> i64 {
    0
}

fn one_short(balance: i64, pages: i64) -> i64 {
    if pages <= 1 { balance - pages } else { balance - pages + 1 }
}

fn corrected(balance: i64, pages: i64) -> i64 {
    balance - pages
}

fn main() {
    let rules: [(&str, Rule); 4] = [
        ("not negative", |_, _, a| a >= 0),
        ("never grows", |b, _, a| a <= b),
        ("shrinks if printed", |b, p, a| a < b || p == 0),
        ("receipt", |b, p, a| a + p == b),
    ];
    let versions: [(&str, Debit); 4] = [
        ("original", original),
        ("take_everything", take_everything),
        ("one_short", one_short),
        ("corrected", corrected),
    ];
    for (debit_name, debit) in versions {
        for (name, holds) in rules {
            let mut failures = 0;
            for balance in 0..256 {
                for pages in 0..=balance {
                    if !holds(balance, pages, debit(balance, pages)) {
                        failures += 1;
                    }
                }
            }
            println!("{debit_name:16} {name:20} {failures:6}");
        }
    }
}
