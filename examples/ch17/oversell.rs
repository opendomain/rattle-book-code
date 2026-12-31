use std::sync::atomic::{AtomicU8, Ordering::SeqCst};
use std::sync::{Barrier, Mutex};
use std::thread;

fn main() {
    // No lock around "check, then take". Every single access is atomic and safe.
    let balance = AtomicU8::new(5);
    let both_have_looked = Barrier::new(2);
    let accepted: u8 = thread::scope(|s| {
        let clients: Vec<_> = (0..2).map(|_| s.spawn(|| {
            let seen = balance.load(SeqCst);
            both_have_looked.wait();                    // force the unlucky timing
            if seen >= 4 { balance.store(seen - 4, SeqCst); 4 } else { 0 }
        })).collect();
        clients.into_iter().map(|c| c.join().unwrap()).sum()
    });
    println!("unlocked: promised {accepted} pages from 5, balance now {}", balance.load(SeqCst));

    // One lock around the whole decision.
    let balance = Mutex::new(5u8);
    let accepted: u8 = thread::scope(|s| {
        let clients: Vec<_> = (0..2).map(|_| s.spawn(|| {
            let mut b = balance.lock().unwrap();
            if *b >= 4 { *b -= 4; 4 } else { 0 }
        })).collect();
        clients.into_iter().map(|c| c.join().unwrap()).sum()
    });
    println!("locked:   promised {accepted} pages from 5, balance now {}", *balance.lock().unwrap());
}
