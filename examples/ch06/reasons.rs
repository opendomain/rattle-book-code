const MAX_JOB: u8 = 100;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Refusal { Suspended, Empty, TooLarge, NoCredit }

fn all_reasons(balance: u8, pages: u8, suspended: bool) -> Vec<Refusal> {
    let checks = [
        (suspended, Refusal::Suspended),
        (pages == 0, Refusal::Empty),
        (pages > MAX_JOB, Refusal::TooLarge),
        (pages > balance, Refusal::NoCredit),
    ];
    checks.iter().filter(|(failed, _)| *failed).map(|&(_, why)| why).collect()
}

struct Open { balance: u8 }
struct Suspended { balance: u8 }

impl Open {
    fn admit(&mut self, pages: u8) -> Result<(), Refusal> {
        if let Some(&first) = all_reasons(self.balance, pages, false).first() {
            return Err(first);
        }
        self.balance -= pages;
        Ok(())
    }
    fn suspend(self) -> Suspended { Suspended { balance: self.balance } }
}

impl Suspended {
    fn reinstate(self) -> Open { Open { balance: self.balance } }
}

fn main() {
    println!("150 pages, 10 credit, suspended: {:?}", all_reasons(10, 150, true));
    println!("nothing wrong:                   {:?}", all_reasons(50, 10, false));
    let mut account = Open { balance: 30 };
    println!("admit 10: {:?}", account.admit(10));
    let held = account.suspend();
    // held.admit(5);       // does not compile: no such method on `Suspended`
    let mut account = held.reinstate();
    println!("admit 50: {:?}", account.admit(50));
    println!("balance: {}", account.balance);
}
