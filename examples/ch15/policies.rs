// One intended job of 3 pages. The reply to the first attempt is lost, so it is sent again.
use std::collections::HashSet;

/// Which value identifies "the same request"? None means nothing is remembered.
type KeyOf = fn(u32, u32) -> Option<u32>; // request id, pages

fn run(name: &str, key_of: KeyOf, ids: &[u32], restart: bool) {
    let (mut balance, mut seen) = (20, HashSet::new());
    for (attempt, &request_id) in ids.iter().enumerate() {
        if restart && attempt == 1 {
            seen.clear(); // the process restarts and forgets
        }
        let is_new = match key_of(request_id, 3) {
            None => true,
            Some(key) => seen.insert(key),
        };
        if is_new {
            balance -= 3;
        }
    }
    println!("{name:34} charged {} pages for {} attempts", 20 - balance, ids.len());
}

fn main() {
    run("no memory", |_, _| None, &[7, 7], false);
    run("remember (owner, pages)", |_, pages| Some(pages), &[7, 7], false);
    run("remember request id", |id, _| Some(id), &[7, 7], false);
    run("new id on every retry", |id, _| Some(id), &[7, 8], false);
    run("request id, then restart", |id, _| Some(id), &[7, 7], true);

    println!();
    let (mut balance, mut seen) = (20, HashSet::new());
    for _request_id in [1, 2] {
        // two jobs the customer really wants
        if seen.insert(3) {
            balance -= 3; // deduplicating on contents
        }
    }
    println!("two intended jobs, keyed on contents: charged {} pages, owed 6", 20 - balance);
}
