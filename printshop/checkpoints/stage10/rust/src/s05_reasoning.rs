//! Stage 5: stating and checking claims about the earlier stages.
use crate::s02_jobs::{Job, admit};
use crate::s04_ledger::Ledger;

// == Types and functions ==
pub fn total(pages: &[u8]) -> u32 {
    match pages {
        [] => 0,
        [x, rest @ ..] => u32::from(*x) + total(rest),
    }
}

// == Propositions and proofs ==
pub fn split(n: u8) -> (u8, u8) {
    (n / 2, n - n / 2)
}

// == Records and pattern analysis ==
pub fn verdict(balance: u8, pages: u8) -> &'static str {
    match admit(balance, pages) {
        Ok(_) => "accepted",
        Err(_) => "refused",
    }
}

// == Tactics and lemmas ==
/// A small fact stated once and reused.
pub fn parts_fit(a: u8, b: u8, whole: u8) -> bool {
    u16::from(a) + u16::from(b) <= u16::from(whole)
}

// == Contracts that are too weak ==
/// Passes "never increases", and is useless.
pub fn take_everything(_balance: u8, _pages: u8) -> u8 {
    0
}

// == Preconditions that exclude users ==
/// Forbids spending the last page.
///
/// The caller must ensure `pages < balance`.
pub fn debit_strict(balance: u8, pages: u8) -> u8 {
    assert!(pages < balance);
    balance - pages
}

/// The same rule, safe for any input.
pub fn try_debit_strict(balance: u8, pages: u8) -> Option<u8> {
    (pages < balance).then(|| debit_strict(balance, pages))
}

// == Trait laws ==
/// Compiles, although this equality is not symmetric.
pub struct Odd(pub u32);
impl PartialEq for Odd {
    fn eq(&self, other: &Self) -> bool {
        self.0 < other.0
    }
}

// == Reviewing specs ==
pub fn weak_spec(before: u8, after: u8) -> bool {
    after <= before
}

// == Loop invariants ==
pub fn count_above(readings: &[u32], limit: u32) -> usize {
    let mut count = 0;
    for (i, &x) in readings.iter().enumerate() {
        debug_assert!(count <= i);
        if x > limit {
            count += 1;
        }
    }
    count
}

pub fn count_up(max: u8) -> u8 {
    let mut i = 0;
    while i < max {
        i += 1;
    }
    i
}

// == Termination measures ==
pub fn reserve_with_retries(ledger: &mut Ledger, id: u64, pages: u8, tries: u8) -> bool {
    for _ in 0..tries {
        if ledger.hold(id, pages) {
            return true;
        }
    }
    false
}

// == Iterators and closures ==
pub fn pages_where(jobs: &[Job], keep: impl Fn(&Job) -> bool) -> u32 {
    jobs.iter()
        .filter(|j| keep(j))
        .map(|j| u32::from(j.pages))
        .sum()
}

// == Separation logic ==
// == Borrows ==
pub fn swap_first_two(pages: &mut [u8]) {
    let (a, b) = pages.split_at_mut(1); // two parts that cannot overlap
    std::mem::swap(&mut a[0], &mut b[0]);
}

pub fn max(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

pub fn half(n: u8) -> u8 {
    let (l, r) = (n / 2, n / 2);
    l + r
}

#[derive(PartialEq, Eq)]
pub struct JobId(pub u32);
pub fn same(a: &JobId, b: &JobId) -> bool {
    a == b
}

pub const LIMIT: u8 = 100;
pub fn cap(n: u8) -> Option<u8> {
    if n < LIMIT { Some(n) } else { Some(LIMIT) }
}

pub fn next_of_three() -> u8 {
    let next = |n: u8| -> u8 {
        assert!(n < 9);
        n + 1
    };
    next(3)
}

pub fn run() {
    let _parts = split(9);
    let _most = max(2, 5);
    let _n = count_above(&[1, 20, 30], 10);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::s01_pages::receipt_holds;

    #[test]
    fn claims() {
        for n in 0..=255u8 {
            let (a, b) = split(n);
            assert!(parts_fit(a, b, n));
            assert!(weak_spec(n, take_everything(n, 1)));
        }
        assert!(!receipt_holds(5, 1, take_everything(5, 1)));
        assert_eq!(try_debit_strict(1, 1), None);
        assert!(Odd(1) == Odd(2) && !(Odd(2) == Odd(1)));
        assert_eq!(total(&[200, 100]), 300);
        let mut v = [1, 2];
        swap_first_two(&mut v);
        assert_eq!(v, [2, 1]);
    }
}
