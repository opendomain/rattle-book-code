// Properties that compare two calls, checked on every pair of bytes.
const MAX_JOB: i64 = 100;

type Admit = fn(i64, i64) -> Result<i64, &'static str>;

fn admit(b: i64, p: i64) -> Result<i64, &'static str> {
    if p == 0 {
        return Err("Empty");
    }
    if p > MAX_JOB {
        return Err("TooLarge");
    }
    if p > b {
        return Err("NoCredit");
    }
    Ok(b - p)
}

/// A later "improvement": small balances get grace.
fn with_loyalty(b: i64, p: i64) -> Result<i64, &'static str> {
    if b < 10 && 0 < p && p <= 10 {
        return Ok(0);
    }
    admit(b, p)
}

fn all(balances: i64, pages: std::ops::Range<i64>, holds: impl Fn(i64, i64) -> bool) -> bool {
    (0..balances).all(|b| pages.clone().all(|p| holds(b, p)))
}

fn check(f: Admit) -> [(&'static str, bool); 4] {
    [
        (
            "more credit never hurts",
            all(255, 0..256, |b, p| f(b, p).is_err() || f(b + 1, p).is_ok()),
        ),
        (
            "a bigger job never helps",
            all(256, 1..255, |b, p| f(b, p + 1).is_err() || f(b, p).is_ok()),
        ),
        (
            "charged exactly the pages",
            all(256, 0..256, |b, p| f(b, p).is_err() || f(b, p) == Ok(b - p)),
        ),
        (
            "richer stays richer",
            all(255, 0..256, |b, p| match (f(b, p), f(b + 1, p)) {
                (Ok(poorer), Ok(richer)) => poorer <= richer,
                _ => true,
            }),
        ),
    ]
}

fn main() {
    let functions: [(&str, Admit); 2] = [("admit", admit), ("with_loyalty", with_loyalty)];
    for (function_name, f) in functions {
        println!("{function_name}");
        for (name, holds) in check(f) {
            println!("    {name:28} {}", if holds { "holds" } else { "BROKEN" });
        }
    }
}
