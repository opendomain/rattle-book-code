// Trait objects: one list holding different types, and the state pattern.
trait Priced {
    fn cents(&self) -> u32;
}

struct Page(u32);
struct Poster;

impl Priced for Page {
    fn cents(&self) -> u32 {
        self.0 * 10
    }
}

impl Priced for Poster {
    fn cents(&self) -> u32 {
        250
    }
}

// The state pattern with a trait object: each state decides what comes next.
trait State {
    fn advance(self: Box<Self>) -> Box<dyn State>;
    fn name(&self) -> &'static str;
}

struct Held;
struct Printed;

impl State for Held {
    fn advance(self: Box<Self>) -> Box<dyn State> {
        Box::new(Printed)
    }
    fn name(&self) -> &'static str {
        "held"
    }
}

impl State for Printed {
    fn advance(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn name(&self) -> &'static str {
        "printed"
    }
}

// The same idea with types: a method exists only where it makes sense.
struct Draft(u32);
struct Paid(u32);

impl Draft {
    fn pay(self) -> Paid {
        Paid(self.0)
    }
}

impl Paid {
    fn print(self) -> String {
        format!("printing {} pages", self.0)
    }
}

fn main() {
    let order: Vec<Box<dyn Priced>> = vec![Box::new(Page(3)), Box::new(Poster)];
    println!("{} cents", order.iter().map(|item| item.cents()).sum::<u32>());

    let mut state: Box<dyn State> = Box::new(Held);
    println!("{}", state.name());
    state = state.advance();
    println!("{}", state.name());

    println!("{}", Draft(4).pay().print()); // `Draft(4).print()` does not compile
}
