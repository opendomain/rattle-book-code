// The C# habit, imitated in Rust: two names for one list.
use std::{cell::RefCell, rc::Rc};

fn main() {
    let queue = Rc::new(RefCell::new(vec!["a", "b", "c"]));
    let audit_log = Rc::clone(&queue); // not a copy
    queue.borrow_mut().remove(0);
    println!("audit log now: {:?}", audit_log.borrow());

    // Changing a list while walking it by position.
    let mut jobs = vec!["paid", "void", "void", "paid"];
    let mut at = 0;
    while at < jobs.len() {
        if jobs[at] == "void" {
            jobs.remove(at); // the next item slides into this position...
        }
        at += 1; // ...and is skipped
    }
    println!("after removing 'void': {jobs:?}");
}
