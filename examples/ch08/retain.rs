fn main() {
    let mut jobs = vec!["paid", "void", "void", "paid"];
    jobs.retain(|&j| j != "void");
    println!("retain: {jobs:?}");

    let queue = vec![String::from("a"), String::from("b")];
    let audit_log = queue.clone();          // a copy, and it says so
    let mut queue = queue;                  // moved into a mutable name
    queue.remove(0);
    println!("queue {queue:?}, audit log {audit_log:?}");
}
