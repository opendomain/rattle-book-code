// A one-line-per-request protocol between a client and a billing process.
// Request: "DEBIT <available> <pages>". Every input line gets exactly one reply line.
use std::io::{BufRead, Cursor};

fn reply(line: &str) -> String {
    let words: Vec<&str> = line.split_ascii_whitespace().collect();
    let [command, available, pages] = words[..] else {
        return "BAD shape".to_string();
    };
    if command != "DEBIT" {
        return "BAD command".to_string();
    }
    match (available.parse::<u8>(), pages.parse::<u8>()) {
        (Ok(a), Ok(p)) => match a.checked_sub(p) {
            Some(rest) => format!("OK {rest}"),
            None => "REFUSED credit".to_string(),
        },
        _ => "BAD number".to_string(),
    }
}

fn main() {
    // A real service reads std::io::stdin().lock(); a fixed input makes the run repeatable.
    let input = Cursor::new("DEBIT 9 4\nDEBIT 3 4\nDEBIT 300 1\nDEBIT 9 -1\nREFUND 9 4\nDEBIT 9\n");
    for line in input.lines() {
        let line = line.expect("reading a line");
        println!("{line:12} -> {}", reply(&line));
    }
}
