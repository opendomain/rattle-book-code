// Read a type as a claim, and a value of that type as evidence for it.
#![allow(dead_code)]

enum Never {}                                   // ⊥: no value can be built

fn both<P, Q>(p: P, q: Q) -> (P, Q) { (p, q) }  // P → Q → P × Q

fn first<P, Q>(pq: (P, Q)) -> P { pq.0 }        // P × Q → P

enum Either<P, Q> { Left(P), Right(Q) }         // P ⊎ Q

fn cases<P, Q, R>(pq: Either<P, Q>, f: fn(P) -> R, g: fn(Q) -> R) -> R {
    match pq {                                  // like `elim`: one arm each
        Either::Left(p) => f(p),
        Either::Right(q) => g(q),
    }
}

fn chain<P, Q, R>(f: impl Fn(P) -> Q, g: impl Fn(Q) -> R) -> impl Fn(P) -> R {
    move |p| g(f(p))                            // (P → Q) → (Q → R) → P → R
}

fn from_false<P>(n: Never) -> P { match n {} }  // ⊥ → P: no cases to handle

fn main() {
    let proof = chain(|n: u8| u16::from(n), |w: u16| w * 2);
    println!("chained: {}", proof(200));
    let choice: Either<u8, &str> = Either::Right("no credit");
    println!("by cases: {}", cases(choice, |n| format!("{n} left"), |s| s.to_string()));
    println!("first of both: {}", first(both(1, "two")));
}
