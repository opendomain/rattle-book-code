use std::sync::Barrier;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::thread;

fn main() {
    let available = AtomicU32::new(10);
    let reserved = AtomicU32::new(0);
    let (moved, looked) = (Barrier::new(2), Barrier::new(2));
    thread::scope(|s| {
        s.spawn(|| {
            available.fetch_sub(4, SeqCst);
            moved.wait();                    // let the observer in between the two updates
            looked.wait();
            reserved.fetch_add(4, SeqCst);
        });
        moved.wait();
        let (a, r) = (available.load(SeqCst), reserved.load(SeqCst));
        println!("observer sees available {a} + reserved {r} = {}", a + r);
        looked.wait();
    });
    let (a, r) = (available.load(SeqCst), reserved.load(SeqCst));
    println!("afterwards     available {a} + reserved {r} = {}", a + r);
}
