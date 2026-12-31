// A refill adds pages. When does the sum fit in a byte?
mod goals;
use goals::{Fact, check};

fn main() {
    let names = ["balance", "extra"];
    let room: [Fact; 1] = [|v| v[0] + v[1] < 256];
    let fits: Fact = |v| v[0] + v[1] <= 255;
    println!("{}", check("sum fits, with room", &names, &room, fits));
    println!("{}", check("sum fits, without room", &names, &[], fits));
    println!("{}", check("debit: no underflow", &["balance", "pages"], &[], |v| v[1] <= v[0]));
}
