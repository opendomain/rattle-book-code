// The shared cases in ../cases/s01.txt. See printshop/cases/README.md.
use printshop::s01_pages::{fits, midpoint, try_debit, try_debit_with_fee};

fn n<T: std::str::FromStr>(word: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    word.parse().unwrap()
}

#[test]
fn shared_cases() {
    let mut checked = 0;
    for line in include_str!("../../cases/s01.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["#", ..] => continue,
            ["try_debit", a, p, want] => {
                let want = (*want != "none").then(|| n(want));
                assert_eq!(try_debit(n(a), n(p)), want, "{line}")
            }
            ["try_debit_with_fee", a, p, want] => {
                let want = (*want != "none").then(|| n(want));
                assert_eq!(try_debit_with_fee(n(a), n(p)), want, "{line}")
            }
            ["fits", a, p, want] => assert_eq!(fits(n(a), n(p)), n::<bool>(want), "{line}"),
            ["midpoint", low, high, want] => {
                assert_eq!(midpoint(n(low), n(high)), n::<u32>(want), "{line}")
            }
            _ => panic!("unknown case: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 0);
}
