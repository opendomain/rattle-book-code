// A jam during printing: how many pages go back?
type Refund = fn(i64, i64, i64) -> Result<i64, &'static str>; // balance, ordered, printed

fn refund(balance: i64, ordered: i64, printed: i64) -> Result<i64, &'static str> {
    if printed > ordered {
        return Err("BadReport");
    }
    let back = ordered - printed;
    if balance + back > 255 {
        return Err("Full");
    }
    Ok(balance + back)
}

/// "Never fails".
fn capped(balance: i64, ordered: i64, printed: i64) -> Result<i64, &'static str> {
    Ok((balance + (ordered - printed).max(0)).min(255))
}

fn no_report_check(balance: i64, ordered: i64, printed: i64) -> Result<i64, &'static str> {
    Ok((balance + (ordered - printed).abs()).min(255))
}

fn broken(f: Refund) -> Vec<&'static str> {
    let sizes = || (0..256).step_by(5); // a coarse grid: 52 values each
    let mut out = std::collections::BTreeSet::new();
    for b in sizes() {
        for o in sizes() {
            for p in sizes() {
                let r = f(b, o, p);
                if p > o {
                    if r != Err("BadReport") {
                        out.insert("bad report refused");
                    }
                } else if b + (o - p) > 255 {
                    if r != Err("Full") {
                        out.insert("overfull refused");
                    }
                } else if r != Ok(b + (o - p)) {
                    out.insert("unprinted pages returned");
                }
            }
        }
    }
    out.into_iter().collect()
}

fn main() {
    let functions: [(&str, Refund); 3] =
        [("refund", refund), ("capped", capped), ("no_report_check", no_report_check)];
    for (name, f) in functions {
        let found = broken(f);
        let found = if found.is_empty() { "nothing".to_string() } else { format!("{found:?}") };
        println!("{name:16} breaks: {found}");
    }
}
