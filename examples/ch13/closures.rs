// The three closure traits, and an iterator of our own.
fn call_twice(mut f: impl FnMut()) {
    f();
    f();
}

fn finish(f: impl FnOnce() -> String) -> String {
    f() // may be called once only
}

fn make_charge(rate: u32) -> impl Fn(u32) -> u32 {
    move |pages| pages * rate // `move`: the closure keeps its own copy of `rate`
}

/// Page numbers in sheets of two, as for double-sided printing.
struct Sheets {
    next: u32,
    last: u32,
}

impl Iterator for Sheets {
    type Item = (u32, Option<u32>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.next > self.last {
            return None;
        }
        let front = self.next;
        let back = (front < self.last).then(|| front + 1);
        self.next = front.saturating_add(2);
        Some((front, back))
    }
}

fn main() {
    let charge = make_charge(10); // Fn: only reads what it captured
    println!("{} {}", charge(3), charge(4));

    let mut count = 0;
    call_twice(|| count += 1); // FnMut: changes what it captured
    println!("count {count}");

    let owner = String::from("ada");
    println!("{}", finish(move || owner)); // FnOnce: gives its capture away

    for (front, back) in (Sheets { next: 1, last: 5 }) {
        println!("{front} {back:?}");
    }
    println!("sheets: {}", Sheets { next: 1, last: 5 }.count());
}
