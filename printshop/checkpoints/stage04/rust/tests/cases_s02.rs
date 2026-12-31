// The shared cases in ../cases/s02.txt. See printshop/cases/README.md.
use printshop::s02_jobs::admit;

fn n<T: std::str::FromStr>(word: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    word.parse().unwrap()
}

#[test]
fn shared_cases() {
    let mut checked = 0;
    for line in include_str!("../../cases/s02.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["#", ..] => continue,
            ["admit", balance, pages, want] => {
                let got = match admit(n(balance), n(pages)) {
                    Ok(left) => left.to_string(),
                    Err(why) => format!("{why:?}"),
                };
                assert_eq!(got, *want, "{line}")
            }
            _ => panic!("unknown case: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 0);
}
