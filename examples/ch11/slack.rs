// For one input, how many different outcomes do the clauses allow?
type Before = (u32, bool, u32); // pages, cancelled, balance
type After = (bool, u32, bool, u32); // result, pages, flag, balance
type Clause = fn(Before, After) -> bool;

/// Every conceivable result of a call: what it returns and what it leaves behind.
fn outcomes() -> Vec<After> {
    let mut all = Vec::new();
    for result in [false, true] {
        for pages in 0..4 {
            for flag in [false, true] {
                for balance in 0..8 {
                    all.push((result, pages, flag, balance));
                }
            }
        }
    }
    all
}

fn first((pages, cancelled, balance): Before, after: After) -> bool {
    cancelled || after.3 == balance + pages
}
fn again((_, cancelled, balance): Before, after: After) -> bool {
    !cancelled || after.3 == balance
}
fn flag(_: Before, after: After) -> bool {
    after.2
}
fn result(before: Before, after: After) -> bool {
    after.0 == !before.1
}
fn pages(before: Before, after: After) -> bool {
    after.1 == before.0
}

fn main() {
    let before = (3, false, 2); // 3 pages, not yet cancelled, balance 2
    let lists: [(&str, &[Clause]); 3] = [
        ("three clauses", &[first, again, flag]),
        ("plus result", &[first, again, flag, result]),
        ("plus pages", &[first, again, flag, result, pages]),
    ];
    for (label, clauses) in lists {
        let allowed: Vec<After> = outcomes()
            .into_iter()
            .filter(|&o| clauses.iter().all(|c| c(before, o)))
            .collect();
        println!("{label:14} {} outcomes allowed, e.g. {:?}", allowed.len(), allowed[0]);
    }
}
