// The shared cases in ../cases/s04.txt. See printshop/cases/README.md.
use printshop::s04_ledger::{Held, Ledger, cancel};

fn n<T: std::str::FromStr>(word: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    word.parse().unwrap()
}

#[test]
fn shared_cases() {
    let mut checked = 0;
    for line in include_str!("../../cases/s04.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["#", ..] => continue,
            ["hold", credit, pages, want, available, reserved] => {
                let mut ledger = Ledger::new(n(credit));
                assert_eq!(ledger.hold(1, n(pages)), *want == "yes", "{line}");
                assert_eq!(ledger.model(), (n(available), n(reserved)), "{line}")
            }
            ["settled_then_cancel", credit, pages, available, reserved] => {
                let mut ledger = Ledger::new(n(credit));
                assert!(
                    ledger.hold(1, n(pages)) && ledger.hold(2, n(pages)),
                    "{line}"
                );
                assert!(ledger.settle_job(1), "{line}");
                let mut job = Held {
                    id: 1,
                    pages: n(pages),
                    cancelled: false,
                };
                assert!(!cancel(&mut ledger, &mut job), "{line}");
                assert_eq!(ledger.model(), (n(available), n(reserved)), "{line}")
            }
            ["cancel_twice", credit, pages, available, reserved] => {
                let mut ledger = Ledger::new(n(credit));
                assert!(ledger.hold(1, n(pages)), "{line}");
                let mut job = Held {
                    id: 1,
                    pages: n(pages),
                    cancelled: false,
                };
                assert!(cancel(&mut ledger, &mut job), "{line}");
                assert!(!cancel(&mut ledger, &mut job), "{line}");
                assert_eq!(ledger.model(), (n(available), n(reserved)), "{line}")
            }
            _ => panic!("unknown case: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 0);
}
