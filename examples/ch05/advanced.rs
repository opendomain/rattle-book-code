// Associated types, operators, supertraits, newtypes, aliases and function pointers.
use std::fmt;
use std::ops::Add;

#[derive(Clone, Copy)]
struct Pages(u32); // a newtype: not interchangeable with cents or job numbers

impl Add for Pages {
    type Output = Pages; // an associated type, chosen once by this implementation
    fn add(self, other: Pages) -> Pages {
        Pages(self.0.saturating_add(other.0))
    }
}

impl fmt::Display for Pages {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} pages", self.0)
    }
}

/// A supertrait: every `Report` must also be `Display`.
trait Report: fmt::Display {
    fn report(&self) -> String {
        format!("== {self} ==")
    }
}

impl Report for Pages {}

type Rule = fn(Pages) -> bool; // an alias for a function pointer type

fn small(pages: Pages) -> bool {
    pages.0 <= 5
}

/// `!` as a return type: this function never returns.
fn give_up(reason: &str) -> ! {
    panic!("{reason}")
}

fn main() {
    let total = Pages(3) + Pages(4);
    println!("{}", total.report());

    let rule: Rule = small;
    println!("small? {}", rule(total));

    let limit: u32 = match "100".parse() {
        Ok(n) => n,
        Err(_) => give_up("bad limit"), // `!` fits where any type is wanted
    };
    println!("limit {limit}");
}
