// A pool of workers fed by a channel, with a clean shutdown.
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

struct Pool {
    jobs: Option<Sender<u32>>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl Pool {
    fn new(size: usize, done: Sender<u32>) -> Pool {
        let (jobs, inbox) = channel::<u32>();
        let inbox = Arc::new(Mutex::new(inbox)); // one queue, shared by the workers
        let workers = (0..size)
            .map(|_| {
                let (inbox, done) = (Arc::clone(&inbox), done.clone());
                thread::spawn(move || loop {
                    // The lock is held while waiting, and released before working.
                    let job = inbox.lock().unwrap().recv();
                    let Ok(pages) = job else { break }; // every sender has gone
                    done.send(pages * 10).unwrap();
                })
            })
            .collect();
        Pool { jobs: Some(jobs), workers }
    }

    fn submit(&self, pages: u32) {
        self.jobs.as_ref().unwrap().send(pages).unwrap();
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.jobs.take()); // closing the channel tells the workers to stop
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }
    }
}

fn main() {
    let (done, results) = channel();
    let pool = Pool::new(3, done);
    for pages in 1..=5 {
        pool.submit(pages);
    }
    drop(pool); // waits for the work to finish
    let mut cents: Vec<u32> = results.iter().collect();
    cents.sort_unstable(); // they arrive in whatever order the workers finish
    println!("{cents:?}");
}
