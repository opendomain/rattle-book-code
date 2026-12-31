// balance - copies * sides, with every number a byte.
type Rule = fn(u32, u32, u32) -> bool; // balance, copies, sides

fn outcome(balance: u32, copies: u32, sides: u32, rules: &[Rule]) -> &'static str {
    if !rules.iter().all(|rule| rule(balance, copies, sides)) {
        return "refused";
    }
    let pages = copies * sides;
    if pages > 255 {
        "product overflows"
    } else if pages > balance {
        "subtraction underflows"
    } else {
        "safe"
    }
}

fn survey(title: &str, rules: &[Rule]) {
    let mut cases = Vec::new();
    for balance in 0..256 {
        for copies in 0..256 {
            for sides in [1, 2] {
                cases.push((balance, copies, sides));
            }
        }
    }
    println!("{title}");
    for kind in ["product overflows", "subtraction underflows"] {
        let example = cases.iter().find(|&&(b, c, s)| outcome(b, c, s, rules) == kind);
        match example {
            None => println!("    {kind:24} never"),
            Some(e) => println!("    {kind:24} e.g. balance, copies, sides = {e:?}"),
        }
    }
}

fn main() {
    let fits: Rule = |_, c, s| c * s <= 255;
    let affordable: Rule = |b, c, s| c * s <= b;
    survey("no requires", &[]);
    survey("requires the product fits", &[fits]);
    survey("requires the balance covers it", &[affordable]);
}
