#[derive(Debug, PartialEq)]
enum Refusal { Empty, TooLarge, NoCredit }

fn admit(balance: u8, pages: u8) -> Result<u8, Refusal> {
    if pages == 0 { return Err(Refusal::Empty); }
    if pages > 100 { return Err(Refusal::TooLarge); }
    balance.checked_sub(pages).ok_or(Refusal::NoCredit)
}

#[cfg(test)]
mod tests {
    use super::{admit, Refusal::*};

    #[test]
    fn the_price_list() {
        // (row of the table, balance, pages, expected)
        let rows = [
            ("last page",          10, 10,  Ok(0)),
            ("one page short",     10, 11,  Err(NoCredit)),
            ("nothing",            10, 0,   Err(Empty)),
            ("largest job",       200, 100, Ok(100)),
            ("just too large",    200, 101, Err(TooLarge)),
            ("large and short",    10, 101, Err(TooLarge)),
        ];
        for (name, balance, pages, expected) in rows {
            assert_eq!(admit(balance, pages), expected, "{name}");
        }
    }
}
