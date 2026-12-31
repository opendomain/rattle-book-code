// Rust is not a proof checker: a "proof" may never arrive.
#![allow(unconditional_recursion, dead_code)]
enum Never {}
fn anything() -> Never { anything() }
fn main() {
    println!("this program type-checks a value of the empty type");
}
