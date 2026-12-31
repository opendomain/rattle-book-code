use std::sync::{Barrier, Mutex};
use std::thread;

/// Each worker takes one lock, waits for the other worker, then asks for a second.
/// `try_lock` reports "would wait" instead of hanging the program.
fn run(label: &str, same_order: bool) {
    let (shop, log) = (Mutex::new(()), Mutex::new(()));
    let ready = Barrier::new(2);
    thread::scope(|s| {
        for worker in 0..2 {
            let (shop, log, ready) = (&shop, &log, &ready);
            s.spawn(move || {
                let (first, second) = if same_order || worker == 0 { (shop, log) } else { (log, shop) };
                let held = first.try_lock();
                ready.wait();
                if held.is_ok() {
                    let blocked = second.try_lock().is_err();
                    ready.wait();
                    println!("{label}: worker holding its first lock must wait: {blocked}");
                } else {
                    ready.wait();                 // queued behind the other worker, holding nothing
                }
            });
        }
    });
}

fn main() {
    run("opposite orders", false);
    run("same order     ", true);
}
