// What must a reviewer know about a program? Follow the dependencies.
use std::collections::BTreeSet;

struct Crate {
    name: &'static str,
    depends_on: &'static [&'static str],
    axioms: &'static [&'static str],
    unproved: &'static [&'static str], // modules
}

const CRATES: [Crate; 4] = [
    Crate { name: "money", depends_on: &[], axioms: &[], unproved: &[] },
    Crate { name: "queue", depends_on: &["money"], axioms: &["lem"], unproved: &[] },
    Crate { name: "device", depends_on: &[], axioms: &[], unproved: &["usb"] },
    Crate { name: "printshop", depends_on: &["queue", "device"], axioms: &[], unproved: &[] },
];

fn find(name: &str) -> &'static Crate {
    CRATES.iter().find(|c| c.name == name).expect("a known crate")
}

/// Every crate underneath this one, deepest first.
fn below(name: &str) -> Vec<&'static str> {
    fn walk(name: &str, seen: &mut Vec<&'static str>) {
        for &dependency in find(name).depends_on {
            if !seen.contains(&dependency) {
                walk(dependency, seen);
                seen.push(dependency);
            }
        }
    }
    let mut seen = Vec::new();
    walk(name, &mut seen);
    seen
}

fn or_dash<T: std::fmt::Debug>(items: Vec<T>) -> String {
    if items.is_empty() { "-".to_string() } else { format!("{items:?}") }
}

fn main() {
    for c in &CRATES {
        let deps = below(c.name);
        let missing: BTreeSet<&str> = deps
            .iter()
            .flat_map(|d| find(d).axioms.iter().copied())
            .filter(|axiom| !c.axioms.contains(axiom))
            .collect();
        let holes: BTreeSet<String> = deps
            .iter()
            .chain([&c.name])
            .flat_map(|d| find(d).unproved.iter().map(move |module| format!("{d}::{module}")))
            .collect();
        println!(
            "{:10} must also list: {}   unproved below: {}",
            c.name,
            or_dash(missing.into_iter().collect()),
            or_dash(holes.into_iter().collect())
        );
    }
    println!();
    for changed in &CRATES {
        let affected: Vec<&str> = CRATES
            .iter()
            .map(|c| c.name)
            .filter(|c| below(c).contains(&changed.name))
            .collect();
        println!(
            "change a contract in {:10} -> re-examine callers in: {}",
            changed.name,
            or_dash(affected)
        );
    }
}
