// Five "sorting" functions against four clauses. Only one function sorts.
use std::collections::BTreeSet;

type Sort = fn(&[u8]) -> Vec<u8>;
type Clause = fn(&[u8], &[u8]) -> bool; // input, output

fn honest(xs: &[u8]) -> Vec<u8> {
    let mut out = xs.to_vec();
    out.sort();
    out
}

fn empty(_xs: &[u8]) -> Vec<u8> {
    Vec::new()
}

fn repeat(xs: &[u8]) -> Vec<u8> {
    xs.iter().min().map_or(Vec::new(), |&smallest| vec![smallest; xs.len()])
}

fn squash(xs: &[u8]) -> Vec<u8> {
    set(xs).into_iter().collect()
}

fn invent(xs: &[u8]) -> Vec<u8> {
    let mut out = squash(xs);
    if let Some(&largest) = xs.iter().max() {
        out.resize(xs.len(), largest);
    }
    out
}

fn set(xs: &[u8]) -> BTreeSet<u8> {
    xs.iter().copied().collect()
}

fn count(xs: &[u8], v: u8) -> usize {
    xs.iter().filter(|&&x| x == v).count()
}

/// Every list of up to four values, each 0, 1 or 2.
fn inputs() -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    let mut longest = all.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|list: &Vec<u8>| (0..3).map(move |x| [list.as_slice(), &[x]].concat()))
            .collect();
        all.extend(longest.clone());
    }
    all
}

fn main() {
    let clauses: [(&str, Clause); 4] = [
        ("in order", |_, o| o.is_sorted()),
        ("same length", |i, o| i.len() == o.len()),
        ("same values", |i, o| set(i) == set(o)),
        ("same counts", |i, o| {
            set(i).union(&set(o)).all(|&v| count(i, v) == count(o, v))
        }),
    ];
    let functions: [(&str, Sort); 5] = [
        ("honest", honest),
        ("empty", empty),
        ("repeat", repeat),
        ("squash", squash),
        ("invent", invent),
    ];
    let inputs = inputs();
    print!("{:14}", "");
    for (name, _) in functions {
        print!("{name:>8}");
    }
    println!();
    for (name, clause) in clauses {
        print!("{name:14}");
        for (_, f) in functions {
            let passes = inputs.iter().all(|i| clause(i, &f(i)));
            print!("{:>8}", if passes { "passes" } else { "-" });
        }
        println!();
    }
}
