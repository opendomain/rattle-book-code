//! Stage 4: the balance becomes a ledger with reserved pages.
use crate::s01_pages::{debit, try_debit};
use crate::s02_jobs::Refusal;

/// Where a job's reservation stands. Pending and Unknown are active; the other stages are final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Pending,
    Unknown,
    Settled,
    Released,
    Cancelled,
}

// == The ledger ==
// == Invariants ==
/// Rule: `available + reserved` fits in a `u8`. Private fields guard it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    available: u8,
    reserved: u8,
    holds: Vec<(u64, u8)>,     // what each job id reserved
    closed: Vec<(u64, Stage)>, // how each finished job ended
    sent: Vec<u64>,            // transmission attempted; outcome may be unknown
}

impl Ledger {
    pub fn new(credit: u8) -> Self {
        Self {
            available: credit,
            reserved: 0,
            holds: Vec::new(),
            closed: Vec::new(),
            sent: Vec::new(),
        }
    }
    pub fn available(&self) -> u8 {
        self.available
    }
    pub fn reserved(&self) -> u8 {
        self.reserved
    }
    pub fn total(&self) -> u8 {
        self.available + self.reserved
    }
    fn reserve(&mut self, pages: u8) -> Result<(), Refusal> {
        self.available = try_debit(self.available, pages).ok_or(Refusal::NoCredit)?;
        self.reserved += pages;
        Ok(())
    }
    fn settle(&mut self, pages: u8) {
        assert!(pages <= self.reserved);
        self.reserved = debit(self.reserved, pages);
    }
    fn release(&mut self, pages: u8) {
        self.settle(pages); // reuse, then give the pages back
        self.available += pages;
    }

    /// Reserves pages for a job and records how many. An id can be used once.
    pub fn hold(&mut self, id: u64, pages: u8) -> bool {
        if self.holds.iter().any(|&(seen, _)| seen == id) || self.reserve(pages).is_err() {
            return false;
        }
        self.holds.push((id, pages));
        true
    }

    /// Where the job with this id stands, or `None` if it was never held.
    pub fn status(&self, id: u64) -> Option<Stage> {
        if let Some(&(_, stage)) = self.closed.iter().find(|&&(seen, _)| seen == id) {
            return Some(stage);
        }
        self.held_pages(id).map(|_| {
            if self.sent.contains(&id) {
                Stage::Unknown
            } else {
                Stage::Pending
            }
        })
    }

    /// Marks the attempt before external I/O. Never send an id twice.
    pub fn begin_print(&mut self, id: u64) -> bool {
        if self.status(id) != Some(Stage::Pending) {
            return false;
        }
        self.sent.push(id);
        true
    }

    pub fn is_unknown(&self, id: u64) -> bool {
        self.status(id) == Some(Stage::Unknown)
    }

    /// The pages a job still holds. A finished job holds none.
    pub fn held_pages(&self, id: u64) -> Option<u8> {
        if self.closed.iter().any(|&(seen, _)| seen == id) {
            return None;
        }
        self.holds
            .iter()
            .find(|&&(seen, _)| seen == id)
            .map(|&(_, pages)| pages)
    }

    /// Does this job still hold exactly this many pages?
    pub fn holds_for(&self, id: u64, pages: u8) -> bool {
        self.held_pages(id) == Some(pages)
    }

    /// The job was printed: its pages are spent. Works once, on a pending job.
    pub fn settle_job(&mut self, id: u64) -> bool {
        match self.held_pages(id) {
            Some(pages) if pages <= self.reserved => {
                self.closed.push((id, Stage::Settled));
                self.settle(pages);
                true
            }
            _ => false,
        }
    }

    /// The job will not print: its pages come back. Works once, on a pending job.
    pub fn release_job(&mut self, id: u64) -> bool {
        match self.held_pages(id) {
            Some(pages) if pages <= self.reserved => {
                self.closed.push((id, Stage::Released));
                self.release(pages);
                true
            }
            _ => false,
        }
    }

    /// The sum over pending jobs. It must always equal `reserved`.
    pub fn pending_pages(&self) -> u32 {
        self.holds
            .iter()
            .filter(|&&(id, _)| self.held_pages(id).is_some())
            .map(|&(_, pages)| u32::from(pages))
            .sum()
    }

    // == Models ==
    /// The ledger seen as two numbers, which is all a rule needs.
    pub fn model(&self) -> (u8, u8) {
        (self.available, self.reserved)
    }
}

// == Old and new state ==
// == Cancellation contract ==
#[derive(Debug)]
pub struct Held {
    pub id: u64,
    pub pages: u8,
    pub cancelled: bool,
}

/// Returns whether pages came back. Only a pending job gives its pages back,
/// and only once, even if the job was copied.
pub fn cancel(ledger: &mut Ledger, job: &mut Held) -> bool {
    if job.cancelled || job.pages > ledger.reserved || ledger.is_unknown(job.id) {
        return false;
    }
    if !ledger.holds_for(job.id, job.pages) {
        return false; // never held, already finished, or a different size
    }
    job.cancelled = true;
    ledger.closed.push((job.id, Stage::Cancelled));
    ledger.release(job.pages);
    true
}

/// A number that starts at zero.
pub struct Counter {
    n: u8,
}

impl Counter {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Counter {
        Counter { n: 0 }
    }
    pub fn model(&self) -> u8 {
        self.n
    }
}

/// The caller must ensure the sum fits in a byte.
pub fn refund(balance: &mut u8, pages: u8) {
    *balance += pages;
}

// == What stays unchanged ==
/// Adds one to `mine` and leaves `other` alone.
pub fn top_up(mine: &mut u8, other: &mut u8) {
    let _untouched = other;
    *mine += 1;
}

pub fn run() {
    let mut ledger = Ledger::new(10);
    let _held = ledger.hold(1, 4);
    let mut job = Held {
        id: 1,
        pages: 4,
        cancelled: false,
    };
    let _first = cancel(&mut ledger, &mut job);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_once() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4));
        let mut job = Held {
            id: 1,
            pages: 4,
            cancelled: false,
        };
        assert!(cancel(&mut ledger, &mut job));
        assert!(!cancel(&mut ledger, &mut job));
        assert_eq!(ledger.model(), (10, 0));
    }

    #[test]
    fn a_copy_of_a_cancelled_job_gets_nothing() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4));
        assert!(ledger.hold(2, 4));
        let mut job = Held {
            id: 1,
            pages: 4,
            cancelled: false,
        };
        let mut copy = Held {
            id: 1,
            pages: 4,
            cancelled: false,
        };
        assert!(cancel(&mut ledger, &mut job));
        assert!(!cancel(&mut ledger, &mut copy));
        assert_eq!(ledger.model(), (6, 4));
    }

    #[test]
    fn a_job_cannot_claim_more_than_it_reserved() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 2));
        assert!(ledger.hold(2, 6));
        let mut greedy = Held {
            id: 1,
            pages: 6,
            cancelled: false,
        };
        assert!(!cancel(&mut ledger, &mut greedy));
        assert_eq!(ledger.model(), (2, 8));
    }

    #[test]
    fn a_settled_job_cannot_refund_another_jobs_hold() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4));
        assert!(ledger.hold(2, 4));
        assert!(ledger.settle_job(1));
        let mut job = Held {
            id: 1,
            pages: 4,
            cancelled: false,
        };
        assert!(!cancel(&mut ledger, &mut job));
        assert_eq!(ledger.model(), (2, 4));
    }

    #[test]
    fn every_final_stage_is_final() {
        let mut ledger = Ledger::new(12);
        for id in 1..=3 {
            assert!(ledger.hold(id, 4));
        }
        let mut third = Held {
            id: 3,
            pages: 4,
            cancelled: false,
        };
        assert!(ledger.settle_job(1));
        assert!(ledger.release_job(2));
        assert!(cancel(&mut ledger, &mut third));
        let before = ledger.model();
        for id in 1..=3 {
            assert!(!ledger.settle_job(id));
            assert!(!ledger.release_job(id));
            assert!(!ledger.hold(id, 1));
        }
        assert_eq!(ledger.model(), before);
        assert_eq!(ledger.status(3), Some(Stage::Cancelled));
        assert_eq!(ledger.pending_pages(), 0);
    }

    #[test]
    fn neighbours_unchanged() {
        let mut all = [Ledger::new(5), Ledger::new(9)];
        assert!(all[0].hold(1, 1));
        assert_eq!(all[1], Ledger::new(9));
    }
}
