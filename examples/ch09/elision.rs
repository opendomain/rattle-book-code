// When a lifetime can be left out, and what `'static` means.
struct Queue {
    owners: Vec<String>,
}

impl Queue {
    // One `&self`: the result is assumed to borrow from it.
    fn first(&self) -> Option<&str> {
        self.owners.first().map(String::as_str)
    }
}

// One reference in, so the result borrows from it.
fn first_word(line: &str) -> &str {
    line.split(' ').next().unwrap_or("")
}

// Two references in: the compiler cannot guess, so you say.
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// Text written in the program lives as long as the program.
fn shop_name() -> &'static str {
    "Print Shop"
}

fn main() {
    let queue = Queue { owners: vec!["ada".into(), "bartholomew".into()] };
    let first = queue.first().unwrap_or("");
    println!("{}", first_word("print 3 pages"));
    println!("{}", longer(first, &queue.owners[1]));
    println!("{}", shop_name());
}
