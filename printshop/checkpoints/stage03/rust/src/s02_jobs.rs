//! Stage 2: give the numbers names, outcomes and errors.
use crate::s01_pages::try_debit;

// == Values, functions, control flow ==
pub const MAX_JOB: u8 = 100;
pub fn total_pages(jobs: &[Job]) -> u32 {
    let mut total = 0;
    for job in jobs {
        total += u32::from(job.pages);
    }
    total
}

// == Structs, enums, patterns ==
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub owner: u32,
    pub pages: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Queued,
    Printing,
    Cancelled,
}
pub fn label(state: State) -> &'static str {
    match state {
        State::Queued => "queued",
        State::Printing => "printing",
        State::Cancelled => "cancelled",
    }
}

// == Traits and generics ==
pub trait Score {
    fn score(&self) -> u8;
}
impl Score for Job {
    fn score(&self) -> u8 {
        self.pages
    }
}
pub fn biggest<T: Score>(items: &[T]) -> Option<&T> {
    items.iter().max_by_key(|x| x.score())
}

// == Collections, text, iterators ==
pub fn big_jobs(jobs: &[Job]) -> usize {
    jobs.iter().filter(|j| j.pages > 10).count()
}
pub fn describe(job: &Job) -> String {
    format!("customer {}: {} pages", job.owner, job.pages)
}

// == Option and Result ==
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    TooLarge,
    NoCredit,
}

// == Accept and reject outcomes ==
// == Two-way specification ==
/// Version 4 of debit: every refusal says why.
pub fn admit(balance: u8, pages: u8) -> Result<u8, Refusal> {
    if pages == 0 {
        return Err(Refusal::Empty);
    }
    if pages > MAX_JOB {
        return Err(Refusal::TooLarge);
    }
    try_debit(balance, pages).ok_or(Refusal::NoCredit)
}

// == Panics abort ==
/// In Rust a panic unwinds and can be caught.
pub fn panic_is_catchable() -> bool {
    std::panic::catch_unwind(|| panic!("no jobs")).is_err()
}

// == Failure contracts ==
/// # Panics
/// If `jobs` is zero.
pub fn per_job(total: u8, jobs: u8) -> u8 {
    total / jobs
}

// == Unchanged ledger on rejection ==
pub fn debit_in_place(balance: &mut u8, pages: u8) -> Result<(), Refusal> {
    *balance = admit(*balance, pages)?; // the write happens only on success
    Ok(())
}

/// Charges two jobs of the same size, stopping at the first refusal.
pub fn admit_twice(balance: u8, pages: u8) -> Result<u8, Refusal> {
    admit(admit(balance, pages)?, pages)
}

/// The state as a number, for storage.
pub fn code(state: State) -> u8 {
    match state {
        State::Queued => 0,
        State::Printing => 1,
        State::Cancelled => 2,
    }
}

/// The larger of two scores.
pub fn best<T: Score>(a: &T, b: &T) -> u8 {
    a.score().max(b.score())
}

pub fn count_big(pages: &[u8]) -> usize {
    pages.iter().filter(|&&p| p > 10).count()
}

pub fn title(name: &str) -> String {
    String::from(name)
}

/// # Panics
/// If there are no jobs.
pub fn require_jobs(count: usize) {
    assert!(count != 0, "no jobs");
}

pub fn run() {
    let job = Job { owner: 7, pages: 3 };
    let _state = code(State::Queued);
    let _answer = admit(2, job.pages);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_directions() {
        for b in 0..=255u8 {
            for p in 1..=MAX_JOB {
                match admit(b, p) {
                    Ok(left) => assert!(p <= b && left == b - p),
                    Err(e) => assert!(p > b && e == Refusal::NoCredit),
                }
            }
        }
    }

    #[test]
    fn rejection_changes_nothing() {
        let mut b = 3;
        assert_eq!(debit_in_place(&mut b, 4), Err(Refusal::NoCredit));
        assert_eq!(b, 3);
    }
}
