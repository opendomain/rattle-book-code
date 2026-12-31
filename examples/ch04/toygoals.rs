// A toy goal generator: walk a function body, collect what must be proved, then search for
// bytes that break each claim.
#[derive(Clone)]
enum Expr {
    Name(&'static str),
    Number(i64),
    Result, // stands for the returned expression inside a promise
    Op(&'static str, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}
use Expr::{Name, Not, Number, Op};

fn op(sign: &'static str, a: Expr, b: Expr) -> Expr {
    Op(sign, Box::new(a), Box::new(b))
}

enum Body {
    Return(Expr),
    If(Expr, Box<Body>, Box<Body>),
    Let(&'static str, Expr, Box<Body>),
}

type Goal = (&'static str, Vec<Expr>, Expr); // kind, known facts, claim
type Promise = (&'static str, Expr);
type Values = Vec<(&'static str, i64)>;

/// Write an expression out; inner operations get parentheses.
fn show(e: &Expr, inner: bool) -> String {
    match e {
        Name(name) => name.to_string(),
        Number(n) => n.to_string(),
        Expr::Result => "result".to_string(),
        Not(test) => format!("not ({})", show(test, false)),
        Op(sign, a, b) => {
            let text = format!("{} {sign} {}", show(a, true), show(b, true));
            if inner { format!("({text})") } else { text }
        }
    }
}

fn value(e: &Expr, env: &Values) -> i64 {
    match e {
        Name(name) => env.iter().find(|(n, _)| n == name).expect("unknown name").1,
        Number(n) => *n,
        Expr::Result => unreachable!("replaced before evaluation"),
        Not(test) => i64::from(value(test, env) == 0),
        Op(sign, a, b) => {
            let (a, b) = (value(a, env), value(b, env));
            match *sign {
                "+" => a + b,
                "-" => a - b,
                "/" => a / b,
                "<" => i64::from(a < b),
                "<=" => i64::from(a <= b),
                ">=" => i64::from(a >= b),
                "==" => i64::from(a == b),
                _ => panic!("unknown operator {sign}"),
            }
        }
    }
}

/// Each + or - raises a goal of its own.
fn arithmetic(e: &Expr, facts: &[Expr], goals: &mut Vec<Goal>) {
    let Op(sign, a, b) = e else { return };
    arithmetic(a, facts, goals);
    arithmetic(b, facts, goals);
    if *sign == "-" {
        goals.push(("no underflow", facts.to_vec(), op("<=", (**b).clone(), (**a).clone())));
    }
    if *sign == "+" {
        let sum = op("+", (**a).clone(), (**b).clone());
        goals.push(("sum fits", facts.to_vec(), op("<", sum, Number(256))));
    }
}

fn replace_result(claim: &Expr, result: &Expr) -> Expr {
    match claim {
        Expr::Result => result.clone(),
        Op(sign, a, b) => op(sign, replace_result(a, result), replace_result(b, result)),
        other => other.clone(),
    }
}

fn walk(body: &Body, facts: &[Expr], ensures: &[Promise], goals: &mut Vec<Goal>) {
    let with = |fact: Expr| [facts, &[fact]].concat();
    match body {
        Body::Return(e) => {
            arithmetic(e, facts, goals);
            for (name, claim) in ensures {
                goals.push((name, facts.to_vec(), replace_result(claim, e)));
            }
        }
        Body::If(test, then, other) => {
            walk(then, &with(test.clone()), ensures, goals);
            walk(other, &with(Not(Box::new(test.clone()))), ensures, goals);
        }
        Body::Let(name, e, rest) => {
            arithmetic(e, facts, goals);
            walk(rest, &with(op("==", Name(name), e.clone())), ensures, goals);
        }
    }
}

/// Look for bytes that satisfy the facts and break the claim.
fn solve(names: &[&'static str], facts: &[Expr], claim: &Expr) -> Option<Values> {
    let mut inputs = vec![0i64; names.len()];
    loop {
        let mut env: Values = names.iter().copied().zip(inputs.iter().copied()).collect();
        // A fact of the form `name == expr` defines a local value.
        for fact in facts {
            if let Op("==", left, right) = fact
                && let Name(name) = **left
            {
                let local = value(right, &env);
                env.push((name, local));
            }
        }
        if facts.iter().all(|f| value(f, &env) != 0) && value(claim, &env) == 0 {
            env.truncate(names.len());
            return Some(env);
        }
        let turn = inputs.iter().rposition(|&v| v < 255)?;
        inputs[turn] += 1;
        inputs[turn + 1..].fill(0);
    }
}

fn report(title: &str, names: &[&'static str], requires: &[Expr], body: Body, ensures: &[Promise]) {
    println!("-- {title}");
    let mut goals = Vec::new();
    walk(&body, requires, ensures, &mut goals);
    for (number, (kind, facts, claim)) in (1..).zip(goals) {
        println!("goal {number} [{kind}]  prove {}", show(&claim, false));
        let known: Vec<String> = facts.iter().map(|f| show(f, false)).collect();
        let known = if known.is_empty() { "nothing".to_string() } else { known.join(", ") };
        println!("    known: {known}");
        match solve(names, &facts, &claim) {
            None => println!("    no counterexample"),
            Some(bad) => {
                let bad: Vec<String> = bad.iter().map(|(n, v)| format!("'{n}': {v}")).collect();
                println!("    FALSE for {{{}}}", bad.join(", "));
            }
        }
    }
}

fn main() {
    let ret = |e| Box::new(Body::Return(e));
    let larger = Body::If(op("<", Name("x"), Name("y")), ret(Name("y")), ret(Name("x")));
    let above = [
        ("above x", op(">=", Expr::Result, Name("x"))),
        ("above y", op(">=", Expr::Result, Name("y"))),
    ];
    report("max", &["x", "y"], &[], larger, &above);

    let charge = || Body::Return(op("-", Name("balance"), Name("pages")));
    let fits = [op("<=", Name("pages"), Name("balance"))];
    report("debit with requires", &["balance", "pages"], &fits, charge(), &[]);
    report("debit without", &["balance", "pages"], &[], charge(), &[]);

    let half_of_n = || op("/", Name("n"), Number(2));
    let sum = ret(op("+", Name("l"), Name("r")));
    let halves = Body::Let("l", half_of_n(), Box::new(Body::Let("r", half_of_n(), sum)));
    report("half", &["n"], &[], halves, &[("not more than n", op("<=", Expr::Result, Name("n")))]);
}
