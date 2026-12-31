// Which facts does the claim lean on? Check with all of them, then drop one at a time.
mod goals;
use goals::{Fact, check};

fn main() {
    let names = ["available", "first", "second"]; // v[0], v[1], v[2]
    let facts: [(&str, Fact); 3] = [
        ("first fits", |v| v[1] <= v[0]),
        ("second fits the rest", |v| v[2] <= v[0] - v[1]),
        ("first is not zero", |v| v[1] > 0),
    ];
    let claim: Fact = |v| v[1] + v[2] <= v[0];

    let all: Vec<Fact> = facts.iter().map(|&(_, fact)| fact).collect();
    println!("{}", check("all three facts", &names, &all, claim));
    for (dropped, _) in facts {
        let rest: Vec<Fact> = facts
            .iter()
            .filter(|&&(name, _)| name != dropped)
            .map(|&(_, fact)| fact)
            .collect();
        println!("{}", check(&format!("without '{dropped}'"), &names, &rest, claim));
    }
}
