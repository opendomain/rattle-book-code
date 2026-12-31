// Which promises does each body keep, on every admitted call?
type Body = fn(i64, i64) -> i64;
type Ensures = fn(i64, i64, i64) -> bool; // balance, pages, result

fn subtract(a: i64, b: i64) -> i64 {
    (a - b).max(0) // natural numbers stop at zero
}

fn main() {
    let bodies: [(&str, Body); 4] = [
        ("exact", |b, p| subtract(b, p)),
        ("take all", |_, _| 0),
        ("charge nothing", |b, _| b),
        ("one short", |b, p| subtract(b, p) + i64::from(p > 1)),
    ];
    let promises: [(&str, &str, Ensures); 4] = [
        ("A", "result <= b", |b, _, r| r <= b),
        ("B", "result < b or p == 0", |b, p, r| r < b || p == 0),
        ("C", "result >= b - p", |b, p, r| r >= subtract(b, p)),
        ("D", "result + p == b", |b, p, r| r + p == b),
    ];
    for (key, text, _) in promises {
        println!("{key}: {text}");
    }
    println!();
    print!("{:16}", "body");
    for (key, _, _) in promises {
        print!("{key:>8}");
    }
    println!();
    for (name, body) in bodies {
        print!("{name:16}");
        for (_, _, ensures) in promises {
            let ok = (0..256).all(|b| (0..=b).all(|p| ensures(b, p, body(b, p))));
            print!("{:>8}", if ok { "accept" } else { "reject" });
        }
        println!();
    }
}
