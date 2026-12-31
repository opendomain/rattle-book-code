// What each promise catches, inside and outside the precondition.
type Body = fn(i64, i64) -> i64;
type Ensures = fn(i64, i64, i64) -> bool; // balance, pages, result

/// Subtraction on natural numbers, as a clause reads it: stops at zero.
fn subtract(a: i64, b: i64) -> i64 {
    (a - b).max(0)
}

fn saturating(b: i64, p: i64) -> i64 {
    subtract(b, p)
}

fn take_everything(_b: i64, _p: i64) -> i64 {
    0
}

fn main() {
    let promises: [(&str, Ensures); 3] = [
        ("result <= b", |b, _, r| r <= b),
        ("result == b - p", |b, p, r| r == subtract(b, p)),
        ("result + p == b", |b, p, r| r + p == b),
    ];
    let bodies: [(&str, Body); 2] =
        [("saturating", saturating), ("take_everything", take_everything)];
    for (body_name, body) in bodies {
        for (name, ensures) in promises {
            let broken = |b: i64, p: i64| !ensures(b, p, body(b, p));
            let (mut fits, mut big) = (0, 0);
            for b in 0..256 {
                for p in 0..256 {
                    if broken(b, p) {
                        if p <= b { fits += 1 } else { big += 1 }
                    }
                }
            }
            println!("{body_name:16} {name:16} broken on {fits:5} fitting, {big:5} oversized");
        }
    }
}
