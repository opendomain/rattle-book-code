// The two arms of `larger`, checked with and without the fact each arm has.
mod goals;
use goals::{Fact, check};

fn main() {
    let names = ["x", "y"];
    let then: [Fact; 1] = [|v| v[0] < v[1]];
    let other: [Fact; 1] = [|v| !(v[0] < v[1])];
    let y_is_at_least_both: Fact = |v| v[1] >= v[0] && v[1] >= v[1];
    let x_is_at_least_both: Fact = |v| v[0] >= v[0] && v[0] >= v[1];
    println!("{}", check("then-arm returns y", &names, &then, y_is_at_least_both));
    println!("{}", check("else-arm returns x", &names, &other, x_is_at_least_both));
    println!("{}", check("else-arm, fact forgotten", &names, &[], x_is_at_least_both));
    println!("{}", check("then-arm, wrong fact", &names, &other, y_is_at_least_both));
}
