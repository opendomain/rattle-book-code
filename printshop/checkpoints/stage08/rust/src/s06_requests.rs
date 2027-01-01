//! Stage 6: requests can arrive twice. Uses the stage 4 ledger.
use crate::s02_jobs::admit;
use crate::s04_ledger::Ledger;
use std::collections::HashMap;

// == Job identity ==
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequestId(pub u64);

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Accepted,
    Refused,
    Conflict,
}

// == Duplicate policy ==
pub fn answer(accepted: bool) -> Outcome {
    if accepted {
        Outcome::Accepted
    } else {
        Outcome::Refused
    }
}

/// A repeated id gets the first answer again, unless it now asks for something else.
pub fn replay(first_pages: u8, accepted: bool, pages: u8) -> Outcome {
    if pages == first_pages {
        answer(accepted)
    } else {
        Outcome::Conflict
    }
}

pub struct Shop {
    pub ledger: Ledger,
    seen: HashMap<RequestId, (u8, bool)>,
}

impl Shop {
    pub fn new(credit: u8) -> Self {
        Self {
            ledger: Ledger::new(credit),
            seen: HashMap::new(),
        }
    }
    // == Proving it ==
    pub fn submit(&mut self, id: RequestId, pages: u8) -> Outcome {
        if let Some(&(first_pages, ok)) = self.seen.get(&id) {
            return replay(first_pages, ok, pages);
        }
        // The stage 2 rules come first: no empty jobs, none above MAX_JOB.
        // The ledger holds the pages under the request's own id.
        let accepted = admit(self.ledger.model().0, pages).is_ok() && self.ledger.hold(id.0, pages);
        self.seen.insert(id, (pages, accepted));
        answer(accepted)
    }
}

pub struct Account {
    balance: u8,
    charged: bool,
}

impl Account {
    pub fn new(balance: u8) -> Account {
        Account {
            balance,
            charged: false,
        }
    }
    pub fn balance(&self) -> u8 {
        self.balance
    }
}

/// The caller must ensure that a first charge fits the balance.
pub fn charge_once(a: &mut Account, pages: u8) {
    if !a.charged {
        assert!(pages <= a.balance);
        a.balance -= pages;
        a.charged = true;
    }
}

pub fn run() {
    let mut shop = Shop::new(20);
    let _first = shop.submit(RequestId(1), 4);
    let _again = shop.submit(RequestId(1), 4);

    let mut account = Account::new(1);
    charge_once(&mut account, 1);
    charge_once(&mut account, 1); // the retry: nothing more is taken
    assert_eq!(account.balance(), 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retried_charge_takes_nothing_more() {
        let mut account = Account::new(1);
        charge_once(&mut account, 1);
        assert_eq!(account.balance(), 0);
        charge_once(&mut account, 1);
        assert_eq!(account.balance(), 0);
    }

    #[test]
    fn retry_charges_once() {
        let mut shop = Shop::new(5);
        assert_eq!(shop.submit(RequestId(1), 2), Outcome::Accepted);
        assert_eq!(shop.submit(RequestId(1), 2), Outcome::Accepted);
        assert_eq!(shop.submit(RequestId(1), 3), Outcome::Conflict);
        assert_eq!(shop.ledger.model(), (3, 2));
    }
}
