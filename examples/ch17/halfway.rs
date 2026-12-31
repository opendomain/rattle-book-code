use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Pause(bool);
impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}

async fn move_early(from: &mut u8, to: &mut u8) {
    Pause(false).await;          // ask for permission
    *from -= 4;
    Pause(false).await;          // write to the log
    *to += 4;
}

async fn move_together(from: &mut u8, to: &mut u8) {
    Pause(false).await;
    Pause(false).await;
    *from -= 4;                  // both changes, with no await between them
    *to += 4;
}

fn drop_after<F: Future>(future: F, polls: u8) {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..polls {
        if future.as_mut().poll(&mut cx).is_ready() { break; }
    }
}

fn main() {
    println!("{:>5}  {:>16}  {:>16}", "polls", "move_early", "move_together");
    for polls in 0..=3 {
        let (mut a, mut b) = (10u8, 0u8);
        drop_after(move_early(&mut a, &mut b), polls);
        let (mut c, mut d) = (10u8, 0u8);
        drop_after(move_together(&mut c, &mut d), polls);
        println!("{polls:>5}  {:>16}  {:>16}",
                 format!("{a} + {b} = {}", a + b), format!("{c} + {d} = {}", c + d));
    }
}
