// With facts that no input satisfies, any claim at all gets through. Count the cases.
mod goals;
use goals::{Fact, check};

fn main() {
    let names = ["balance", "pages"];
    let impossible: [Fact; 1] = [|v| v[1] < 0];
    let clash: [Fact; 2] = [|v| v[1] > v[0], |v| v[0] == 255];
    let nonsense: Fact = |_| false;
    println!("{}", check("nonsense claim, pages < 0", &names, &impossible, nonsense));
    println!("{}", check("nonsense claim, clash", &names, &clash, nonsense));
}
