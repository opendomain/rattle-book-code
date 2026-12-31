// The test attributes beyond `#[test]`.
pub fn pages_left(balance: u32, pages: u32) -> u32 {
    assert!(pages <= balance, "not enough credit");
    balance - pages
}

#[cfg(test)]
mod tests {
    use super::*; // a child module sees its parent's private items too

    #[test]
    fn the_last_page_is_charged() {
        assert_eq!(pages_left(1, 1), 0, "balance 1, pages 1");
        assert_ne!(pages_left(2, 1), 2);
    }

    #[test]
    #[should_panic(expected = "not enough credit")]
    fn too_many_pages_panic() {
        pages_left(0, 1);
    }

    #[test]
    fn a_test_may_use_the_question_mark() -> Result<(), std::num::ParseIntError> {
        assert_eq!(pages_left("5".parse()?, 2), 3);
        Ok(())
    }

    #[test]
    #[ignore = "slow: every pair up to 10,000"]
    fn every_small_pair() {
        for balance in 0..=10_000 {
            for pages in 0..=balance {
                assert_eq!(pages_left(balance, pages) + pages, balance);
            }
        }
    }
}
