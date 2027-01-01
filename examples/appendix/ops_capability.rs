// A function is handed only what it may touch, and the signature shows it.
trait Outbox { fn send(&mut self, line: &str); }

#[derive(Default)]
struct Memory(Vec<String>);
impl Outbox for Memory {
    fn send(&mut self, line: &str) { self.0.push(line.to_string()); }
}

/// No clock, no files, no network: `now` is a number and `out` is the only way out.
fn remind(now: u64, due: u64, out: &mut impl Outbox) {
    if now >= due { out.send("your job is ready"); }
}

fn main() {
    let mut sent = Memory::default();
    remind(5, 10, &mut sent);
    remind(10, 10, &mut sent);
    println!("{:?}", sent.0);
}

#[test]
fn nothing_is_sent_early() {
    let mut sent = Memory::default();
    remind(9, 10, &mut sent);
    assert!(sent.0.is_empty());
}
