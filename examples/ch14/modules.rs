// Modules, privacy and `use`, in one file.
mod shop {
    pub mod ledger {
        #[derive(Debug, Default)]
        pub struct Account {
            credit: u32, // private: only this module can change it
        }

        impl Account {
            pub fn credit(&self) -> u32 {
                self.credit
            }

            pub fn add(&mut self, pages: u32) {
                self.credit = self.credit.saturating_add(limit(pages));
            }
        }

        fn limit(pages: u32) -> u32 {
            pages.min(super::MAX_TOP_UP) // `super` is the module around this one
        }
    }

    const MAX_TOP_UP: u32 = 500;

    pub use ledger::Account; // re-export: callers need not know about `ledger`
}

use shop::Account;

fn main() {
    let mut account = Account::default();
    account.add(900);
    println!("{}", account.credit());
    println!("{:?}", crate::shop::ledger::Account::default());
    // account.credit = 9_000_000; // error[E0616]: field `credit` is private
}
