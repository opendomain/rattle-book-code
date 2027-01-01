// The shared cases in ../cases/s07.txt. See printshop/cases/README.md.
use printshop::s04_ledger::Ledger;
use printshop::s07_printer::{Fake, Reply, print_reserved};

fn n<T: std::str::FromStr>(word: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    word.parse().unwrap()
}

#[test]
fn shared_cases() {
    let mut checked = 0;
    for line in include_str!("../../cases/s07.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["#", ..] => continue,
            ["print", credit, pages, reply, available, reserved] => {
                let reply = match *reply {
                    "Done" => Reply::Done,
                    "Refused" => Reply::Refused,
                    _ => Reply::TimedOut,
                };
                let mut ledger = Ledger::new(n(credit));
                assert!(ledger.hold(1, n(pages)), "{line}");
                print_reserved(&mut Fake { reply }, &mut ledger, 1);
                assert_eq!(ledger.model(), (n(available), n(reserved)), "{line}")
            }
            _ => panic!("unknown case: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 0);
}
