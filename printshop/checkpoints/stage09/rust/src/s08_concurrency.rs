//! Stage 8: many callers at once.
use crate::s06_requests::{Outcome, RequestId, Shop};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

// == Threads and locks ==
/// Uses the ids `0..threads`, so a second batch on the same shop is a retry of the
/// first: it gets the same answers back and reserves nothing more.
pub fn submit_from_threads(shop: Arc<Mutex<Shop>>, threads: u64) -> u64 {
    let workers: Vec<_> = (0..threads)
        .map(|n| {
            let shop = Arc::clone(&shop);
            std::thread::spawn(move || shop.lock().unwrap().submit(RequestId(n), 1))
        })
        .collect();
    workers
        .into_iter()
        .filter_map(|w| w.join().ok())
        .filter(|o| *o == Outcome::Accepted)
        .count() as u64
}

fn count_on_a_thread() {
    let pages = Arc::new(Mutex::new(0u32));
    let other = Arc::clone(&pages);
    let worker = std::thread::spawn(move || {
        let mut g = other.lock().unwrap();
        *g = g.wrapping_add(1);
    });
    let _done = worker.join();
}

// == Lock levels and deadlocks ==
/// Rust has no lock levels: the order between locks is left to the reader.
pub fn update(accounts: &Mutex<u32>) {
    let mut g = accounts.lock().unwrap();
    *g = g.wrapping_add(1);
    drop(g);
}

/// Order: the shop first, then the log. Nothing checks this.
pub fn submit_and_log(shop: &Mutex<Shop>, log: &Mutex<Vec<u64>>, id: u64) {
    let mut shop = shop.lock().unwrap();
    let mut log = log.lock().unwrap();
    shop.submit(RequestId(id), 1);
    log.push(id);
}

// == Atomics and memory ordering ==
static NEXT_ID: AtomicU32 = AtomicU32::new(0);
pub fn next_id() -> u32 {
    NEXT_ID.fetch_add(2, Ordering::Relaxed)
}

/// Waits once, so that a caller can drop the future in the middle.
struct Pause(bool);
impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            Poll::Pending
        }
    }
}

/// Nothing states that this stays even.
pub struct Even(AtomicU32);
impl Even {
    pub fn next(&self) -> u32 {
        self.0.fetch_add(2, Ordering::Relaxed)
    }
}

/// The same rule on an ordinary number. Only the methods can change it.
pub struct EvenCount {
    n: u8,
}
impl EvenCount {
    #[allow(clippy::new_without_default)]
    pub fn new() -> EvenCount {
        EvenCount { n: 0 }
    }
    /// The caller must ensure the count is below 254.
    pub fn step(&mut self) {
        assert!(self.n < 254);
        self.n += 2;
    }
}

// == Async and pinning ==
pub async fn send(pages: u8) -> u8 {
    pages
}
pub struct Wrapper<F> {
    pub fut: Pin<Box<F>>,
}

// == Cancellation ==
pub async fn pause() {}

pub async fn add_page_later(pages: &mut u8) {
    Pause(false).await;
    *pages += 1; // skipped if the future is dropped while paused
}

/// Polls a future `polls` times, then drops it. Returns whether it finished.
pub fn poll_times(future: impl Future<Output = ()>, polls: u8) -> bool {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    (0..polls).any(|_| future.as_mut().poll(&mut cx).is_ready())
}

pub fn run() {
    count_on_a_thread();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_batch_reserves_nothing_more() {
        let shop = Arc::new(Mutex::new(Shop::new(20)));
        assert_eq!(submit_from_threads(Arc::clone(&shop), 5), 5);
        assert_eq!(submit_from_threads(Arc::clone(&shop), 5), 5);
        assert_eq!(shop.lock().unwrap().ledger.model(), (15, 5));
    }

    #[test]
    fn ten_threads_five_pages() {
        let shop = Arc::new(Mutex::new(Shop::new(5)));
        assert_eq!(submit_from_threads(shop, 10), 5);
    }

    #[test]
    fn dropped_future_changes_nothing() {
        let mut n = 0;
        assert!(!poll_times(add_page_later(&mut n), 1));
        assert_eq!(n, 0);
        assert!(poll_times(add_page_later(&mut n), 2));
        assert_eq!(n, 1);
    }
}
