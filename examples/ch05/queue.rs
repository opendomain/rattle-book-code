use std::collections::{BTreeMap, VecDeque};
use std::fmt;

mod account {
    /// Pages a customer may still print. The field is private on purpose.
    #[derive(Debug)]
    pub struct Balance(u8);

    impl Balance {
        pub fn new(pages: u8) -> Self {
            Balance(pages)
        }
        pub fn remaining(&self) -> u8 {
            self.0
        }
        pub fn debit(&mut self, pages: u8) -> Result<(), super::Refusal> {
            match self.0.checked_sub(pages) {
                Some(left) => {
                    self.0 = left;
                    Ok(())
                }
                None => Err(super::Refusal::Short { needed: pages, had: self.0 }),
            }
        }
    }
}

#[derive(Debug)]
enum Refusal {
    NoAccount(u32),
    Short { needed: u8, had: u8 },
    Empty,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoAccount(who) => write!(f, "no account for customer {who}"),
            Refusal::Short { needed, had } => write!(f, "needs {needed}, has {had}"),
            Refusal::Empty => write!(f, "a job of no pages"),
        }
    }
}

struct Job {
    owner: u32,
    pages: u8,
}

fn serve(job: &Job, accounts: &mut BTreeMap<u32, account::Balance>) -> Result<u8, Refusal> {
    if job.pages == 0 {
        return Err(Refusal::Empty);
    }
    let balance = accounts.get_mut(&job.owner).ok_or(Refusal::NoAccount(job.owner))?;
    balance.debit(job.pages)?;
    Ok(balance.remaining())
}

fn main() {
    let mut accounts = BTreeMap::from([(7, account::Balance::new(20))]);
    let mut queue: VecDeque<Job> = [(7, 12), (9, 1), (7, 12), (7, 0), (7, 8)]
        .into_iter()
        .map(|(owner, pages)| Job { owner, pages })
        .collect();

    while let Some(job) = queue.pop_front() {
        match serve(&job, &mut accounts) {
            Ok(left) => println!("{} pages for {}: ok, {left} left", job.pages, job.owner),
            Err(why) => println!("{} pages for {}: refused, {why}", job.pages, job.owner),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_leaves_the_balance_alone() {
        let mut balance = account::Balance::new(5);
        assert!(balance.debit(6).is_err());
        assert_eq!(balance.remaining(), 5);
    }

    #[test]
    fn the_last_page_can_be_spent() {
        let mut balance = account::Balance::new(5);
        assert!(balance.debit(5).is_ok());
        assert_eq!(balance.remaining(), 0);
    }
}
