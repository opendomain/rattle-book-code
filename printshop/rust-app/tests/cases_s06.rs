// The shared cases in ../cases/s06.txt. See printshop/cases/README.md.
use printshop::s06_requests::{RequestId, Shop};

fn n<T: std::str::FromStr>(word: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    word.parse().unwrap()
}

#[test]
fn shared_cases() {
    let mut checked = 0;
    for line in include_str!("../../cases/s06.txt").lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["#", ..] => continue,
            ["submit", credit, requests, outcomes, available, reserved] => {
                let mut shop = Shop::new(n(credit));
                let got: Vec<String> = requests
                    .split(',')
                    .map(|request| {
                        let (id, pages) = request.split_once(':').unwrap();
                        format!("{:?}", shop.submit(RequestId(n(id)), n(pages)))
                    })
                    .collect();
                assert_eq!(got.join(","), *outcomes, "{line}");
                assert_eq!(shop.ledger.model(), (n(available), n(reserved)), "{line}")
            }
            _ => panic!("unknown case: {line}"),
        }
        checked += 1;
    }
    assert!(checked > 0);
}
