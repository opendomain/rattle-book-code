// Two futures making progress on one thread, with an executor small enough to read.
use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// "Not ready" once, then ready: a stand-in for waiting on a device.
struct Yield(bool);

impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            context.waker().wake_by_ref(); // ask to be polled again
            Poll::Pending
        }
    }
}

async fn print(name: &str, pages: u32) -> u32 {
    for page in 1..=pages {
        println!("{name}: page {page}");
        Yield(false).await; // let others run
    }
    pages
}

/// Poll both until both have finished.
async fn both<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut x, mut y) = (None, None);
    std::future::poll_fn(move |context| {
        if x.is_none() && let Poll::Ready(value) = a.as_mut().poll(context) {
            x = Some(value);
        }
        if y.is_none() && let Poll::Ready(value) = b.as_mut().poll(context) {
            y = Some(value);
        }
        if x.is_some() && y.is_some() {
            Poll::Ready((x.take().unwrap(), y.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

/// An executor that keeps asking. A real one sleeps until it is woken.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn main() {
    let (a, b) = block_on(both(print("poster", 3), print("flyer", 2)));
    println!("{} pages", a + b);
}
