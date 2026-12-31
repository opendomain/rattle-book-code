//! Stage 4: the balance becomes a ledger with reserved pages.
use crate::s01_pages::{debit, try_debit};
use crate::s02_jobs::Refusal;

// == The ledger ==
// == Invariants ==
/// Rule: `available + reserved` fits in a `u8`. Private fields guard it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    available: u8,
    reserved: u8,
    cancelled: Vec<u32>,   // ids of jobs already cancelled
    holds: Vec<(u32, u8)>, // what each job id reserved
}

impl Ledger {
    pub fn new(credit: u8) -> Self {
        Self {
            available: credit,
            reserved: 0,
            cancelled: Vec::new(),
            holds: Vec::new(),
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
    pub fn reserve(&mut self, pages: u8) -> Result<(), Refusal> {
        self.available = try_debit(self.available, pages).ok_or(Refusal::NoCredit)?;
        self.reserved += pages;
        Ok(())
    }
    pub fn settle(&mut self, pages: u8) {
        assert!(pages <= self.reserved);
        self.reserved = debit(self.reserved, pages);
    }
    pub fn release(&mut self, pages: u8) {
        self.settle(pages); // reuse, then give the pages back
        self.available += pages;
    }

    /// Reserves pages for a job and records how many. An id can be used once.
    pub fn hold(&mut self, id: u32, pages: u8) -> bool {
        if self.holds.iter().any(|&(seen, _)| seen == id) || self.reserve(pages).is_err() {
            return false;
        }
        self.holds.push((id, pages));
        true
    }

    /// Did this job reserve exactly this many pages?
    pub fn holds_for(&self, id: u32, pages: u8) -> bool {
        self.holds.contains(&(id, pages))
    }

    /// Has a job with this id already been cancelled?
    pub fn was_cancelled(&self, id: u32) -> bool {
        self.cancelled.contains(&id)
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
    pub id: u32,
    pub pages: u8,
    pub cancelled: bool,
}

/// Returns whether pages came back. A job id gives its pages back at most once,
/// even if the job was copied.
pub fn cancel(ledger: &mut Ledger, job: &mut Held) -> bool {
    if job.cancelled || ledger.was_cancelled(job.id) || job.pages > ledger.reserved {
        return false;
    }
    if !ledger.holds_for(job.id, job.pages) {
        return false; // this job never reserved that many pages
    }
    job.cancelled = true;
    ledger.cancelled.push(job.id);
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
    fn neighbours_unchanged() {
        let mut all = [Ledger::new(5), Ledger::new(9)];
        all[0].reserve(1).unwrap();
        assert_eq!(all[1], Ledger::new(9));
    }
}
