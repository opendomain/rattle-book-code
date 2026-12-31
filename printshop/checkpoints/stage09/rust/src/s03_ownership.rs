//! Stage 3: who owns a job, and who may change it.
use crate::s02_jobs::Job;

// == Moves and copies ==
pub fn submit(queue: &mut Vec<Job>, job: Job) {
    queue.push(job); // `job` is moved; the caller cannot use it again
}

// == Shared and mutable borrows ==
pub fn peek(queue: &[Job]) -> Option<&Job> {
    queue.first()
}
/// The caller must ensure the job is below 255 pages.
pub fn add_page(job: &mut Job) {
    assert!(job.pages < 255);
    job.pages += 1;
}

// == Lifetimes ==
pub fn larger<'a>(a: &'a Job, b: &'a Job) -> &'a Job {
    if a.pages < b.pages { b } else { a }
}

// == Linear types and Drop ==
/// Rust can only warn about a ticket that is thrown away.
#[must_use = "finish the ticket"]
pub struct Ticket(pub Job);
pub fn finish(ticket: Ticket) -> u8 {
    let Ticket(Job { pages, .. }) = ticket;
    pages
}

pub fn open(job: Job) -> Ticket {
    Ticket(job)
}

/// Finishes every ticket. None may be left behind.
pub fn drain(tickets: std::vec::IntoIter<Ticket>) {
    for ticket in tickets {
        let _pages = finish(ticket);
    }
}

pub fn run() {
    let mut job = Job { owner: 7, pages: 3 };
    add_page(&mut job);
    let mut queue = Vec::new();
    submit(&mut queue, job.clone());
    let _seen = peek(&queue);
    let _done = finish(open(job));
}
