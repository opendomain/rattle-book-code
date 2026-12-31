use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

fn main() {
    let tray = Arc::new(AtomicU32::new(0));          // pages that physically came out
    let (reply_tx, reply_rx) = mpsc::channel();
    let device_tray = Arc::clone(&tray);
    let device = thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));    // a slow printer
        device_tray.fetch_add(4, Ordering::SeqCst);
        let _ = reply_tx.send("done");
    });

    let heard = reply_rx.recv_timeout(Duration::from_millis(50));
    println!("program hears: {heard:?}");
    println!("pages in tray at that moment: {}", tray.load(Ordering::SeqCst));
    device.join().unwrap();
    println!("pages in tray a little later:  {}", tray.load(Ordering::SeqCst));
    println!("the late reply was waiting:    {:?}", reply_rx.try_recv());
}
