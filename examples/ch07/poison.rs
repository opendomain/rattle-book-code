use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));      // keep the output quiet
    let balance = Arc::new(Mutex::new(20u8));
    let shared = Arc::clone(&balance);

    let worker = thread::spawn(move || {
        let mut guard = shared.lock().unwrap();
        *guard -= 12;                             // charged ...
        panic!("printer jam");                    // ... and never finished
    });

    println!("worker ended with a panic: {}", worker.join().is_err());
    match balance.lock() {
        Ok(value) => println!("balance {value}"),
        Err(poisoned) => println!("lock is poisoned; balance left at {}", *poisoned.into_inner()),
    }
}
