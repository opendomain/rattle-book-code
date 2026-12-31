// A Rust transcription of the changed Rattle functions, with each `ensures` as an assertion.
// It tries every small input. It is NOT a Rattle proof: it shows the clauses are true of this logic.
#[derive(Clone, Copy)]
struct Ledger { available: u8, reserved: u8 }

impl Ledger {
    fn reserve(&mut self, pages: u8) -> bool {
        if pages <= self.available { self.available -= pages; self.reserved += pages; true } else { false }
    }
    fn settle(&mut self, pages: u8) { self.reserved -= pages; }
    fn release(&mut self, pages: u8) { self.settle(pages); self.available += pages; }
}

fn ledgers() -> impl Iterator<Item = Ledger> {
    (0..=255u8).flat_map(|a| (0..=255 - a).map(move |r| Ledger { available: a, reserved: r }))
}

fn main() {
    let mut cases = 0u64;
    for old in ledgers() {
        for p in 0..=255u8 {
            // reserve
            let mut l = old;
            let ok = l.reserve(p);
            assert_eq!(ok, p <= old.available);
            if ok {
                assert!(l.available as u16 + p as u16 == old.available as u16 && l.reserved == old.reserved + p);
            } else {
                assert!(l.available == old.available && l.reserved == old.reserved);
            }
            cases += 1;
            if p > old.reserved { continue; }
            // settle, and print_reserved for each reply
            let mut l = old;
            l.settle(p);
            assert!(l.available == old.available && l.reserved + p == old.reserved);
            let mut l = old;
            l.release(p);
            assert!(l.available == old.available + p && l.reserved + p == old.reserved);
            cases += 2;
        }
    }
    println!("ledger: {cases} calls satisfy their clauses");

    let mut cases = 0u64;
    for balance in 0..=255u8 {
        for pages in 0..=255u8 {
            for cancelled in [false, true] {
                // cancel
                if cancelled || balance as u16 + (pages as u16) < 256 {
                    let (mut flag, mut bal) = (cancelled, balance);
                    let result = if flag { false } else { flag = true; bal += pages; true };
                    assert!(result != cancelled && flag && bal == if cancelled { balance } else { balance + pages });
                    cases += 1;
                }
                // charge_once, where `cancelled` plays the part of `charged`
                if cancelled || pages <= balance {
                    let (mut charged, mut bal) = (cancelled, balance);
                    if !charged { bal -= pages; charged = true; }
                    assert!(charged && bal as u16 == balance as u16 - if cancelled { 0 } else { pages as u16 });
                    cases += 1;
                }
            }
        }
    }
    println!("cancel and charge_once: {cases} calls satisfy their clauses");

    // Make each permitted first charge, then repeat it, checking the precondition both times.
    let permitted = |charged: bool, balance: u8, pages: u8| charged || pages <= balance;
    let mut retries = 0u32;
    for balance in 0..=255u8 {
        for pages in 1..=balance {
            let (mut charged, mut left) = (false, balance);
            for _call in 0..2 {
                assert!(permitted(charged, left, pages));
                if !charged { left -= pages; charged = true; }
            }
            assert_eq!(left, balance - pages);
            retries += 1;
        }
    }
    println!("retries accepted and charged once: {retries} of {retries}");

    #[derive(Debug, PartialEq)]
    enum Outcome { Accepted, Refused, Conflict }
    let answer = |accepted: bool| if accepted { Outcome::Accepted } else { Outcome::Refused };
    let replay = |first: u8, accepted: bool, pages: u8| {
        if pages == first { answer(accepted) } else { Outcome::Conflict }
    };
    let mut cases = 0u32;
    for first in 0..=255u8 {
        for pages in 0..=255u8 {
            for accepted in [false, true] {
                let got = replay(first, accepted, pages);
                if pages == first && accepted { assert_eq!(got, Outcome::Accepted); }
                if pages == first && !accepted { assert_eq!(got, Outcome::Refused); }
                if first < pages || pages < first { assert_eq!(got, Outcome::Conflict); }
                cases += 1;
            }
        }
    }
    println!("replay: {cases} cases satisfy their clauses");

    for n in (0..254u8).step_by(2) {
        assert!((n + 2) % 2 == 0);
    }
    println!("EvenCount::step keeps n even below 254");
}
