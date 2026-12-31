// Weak promises accept bad code. The four clauses do not.
#![allow(dead_code)] // this program uses only part of spec.rs
mod spec;
use spec::{CLAUSES, Clause, Function, Reply, admit, broken_clauses};

fn lazy(_b: i64, _p: i64) -> Reply {
    Reply::NoCredit
}

fn undercharge(b: i64, p: i64) -> Reply {
    match admit(b, p) {
        Reply::Left(_) => Reply::Left(b),
        refusal => refusal,
    }
}

fn main() {
    let one_way = [Clause {
        name: "accepts only fitting jobs",
        applies: |_, _| true,
        holds: |b, p, r| !spec::accepted(r) || p <= b,
    }];
    let bounded = [Clause {
        name: "never gains pages",
        applies: |_, _| true,
        holds: |b, _, r| match r {
            Reply::Left(rest) => rest <= b,
            _ => true,
        },
    }];
    let lists: [(&str, &[Clause]); 3] =
        [("one-way", &one_way), ("never gains", &bounded), ("four clauses", &CLAUSES)];
    let functions: [(&str, Function); 3] =
        [("admit", admit), ("lazy", lazy), ("undercharge", undercharge)];
    for (label, clauses) in lists {
        for (name, f) in functions {
            let passes = broken_clauses(f, clauses).is_empty();
            let verdict = if passes { "passes" } else { "rejected" };
            println!("{label:13} {name:12} {verdict}");
        }
    }
}
