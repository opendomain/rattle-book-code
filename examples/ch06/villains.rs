// Seven implementations of admit, each held against the four clauses.
#[allow(dead_code)] // not every item in spec.rs is used here
mod spec;
use spec::{CLAUSES, Function, MAX_JOB, Reply, admit, broken_clauses};

fn lazy(_b: i64, _p: i64) -> Reply {
    Reply::NoCredit
}

fn greedy(b: i64, p: i64) -> Reply {
    Reply::Left((b - p).max(0))
}

fn last_page(b: i64, p: i64) -> Reply {
    if 0 < p && p <= MAX_JOB && p == b { Reply::NoCredit } else { admit(b, p) }
}

fn credit_first(b: i64, p: i64) -> Reply {
    if p > b { Reply::NoCredit } else { admit(b, p) }
}

fn free_zero(b: i64, p: i64) -> Reply {
    if p == 0 { Reply::Left(b) } else { admit(b, p) }
}

fn limit_off_by_one(b: i64, p: i64) -> Reply {
    if p >= MAX_JOB { Reply::TooLarge } else { admit(b, p) }
}

fn main() {
    let implementations: [(&str, Function); 7] = [
        ("admit", admit),
        ("lazy", lazy),
        ("greedy", greedy),
        ("last_page", last_page),
        ("credit_first", credit_first),
        ("free_zero", free_zero),
        ("limit_off_by_one", limit_off_by_one),
    ];
    print!("{:18}", "implementation");
    for clause in &CLAUSES {
        print!("{:>10}", clause.name);
    }
    println!();
    for (name, f) in implementations {
        let failed = broken_clauses(f, &CLAUSES);
        print!("{name:18}");
        for clause in &CLAUSES {
            print!("{:>10}", if failed.contains(&clause.name) { "FAILS" } else { "-" });
        }
        println!();
    }
}
