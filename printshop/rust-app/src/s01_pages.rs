//! Stage 1: one balance, one number of pages.

// == Midpoint bug and contract ==
/// Panics in debug builds and wraps in release builds for large inputs.
pub fn midpoint_v1(low: u32, high: u32) -> u32 {
    (low + high) / 2
}
pub fn midpoint(low: u32, high: u32) -> u32 {
    assert!(low <= high);
    low + (high - low) / 2
}

// == The debit bug ==
/// Version 1, deliberately wrong: the last page is free.
pub fn debit_v1(available: u8, pages: u8) -> u8 {
    if pages < available {
        available - pages
    } else {
        available
    }
}

// == Choosing the rule ==
/// What a correct debit must satisfy, written once and reused by every later check.
pub fn receipt_holds(before: u8, pages: u8, after: u8) -> bool {
    u16::from(after) + u16::from(pages) == u16::from(before)
}

// == requires and ensures ==
/// Version 2. The caller must ensure `pages <= available`.
pub fn debit(available: u8, pages: u8) -> u8 {
    debug_assert!(pages <= available);
    available - pages
}

// == The caller's branch ==
/// Version 3: built on `debit`, and safe for any input.
pub fn try_debit(available: u8, pages: u8) -> Option<u8> {
    (pages <= available).then(|| debit(available, pages))
}

// == Totality and the 255 boundary ==
pub fn fits(available: u8, pages: u8) -> bool {
    try_debit(available, pages).is_some()
}

// == Exercises ==
/// The caller must ensure `pages + 1 <= available`.
pub fn debit_with_fee(available: u8, pages: u8) -> u8 {
    assert!(pages < available);
    available - pages - 1
}

/// The same charge, safe for any input.
pub fn try_debit_with_fee(available: u8, pages: u8) -> Option<u8> {
    (pages < available).then(|| debit_with_fee(available, pages))
}

pub fn run() {
    let _buggy = debit_v1(1, 1);
    let _fixed = try_debit(1, 1);
    let _mid = midpoint(2, 8);
}

#[cfg(test)]
mod tests {
    use super::*;

    // == Python experiment and repair ==
    // == Paper proof and exercises ==
    #[test]
    fn every_admitted_case() {
        let (mut cases, mut bad) = (0u32, 0u32);
        for b in 0..=255u8 {
            for p in 0..=b {
                cases += 1;
                if !receipt_holds(b, p, debit_v1(b, p)) {
                    bad += 1;
                }
                assert!(receipt_holds(b, p, debit(b, p)));
            }
        }
        assert_eq!((cases, bad), (32_896, 255));
        let zero_fails = (0..=255u8)
            .flat_map(|b| (0..=b).map(move |p| (b, p)))
            .filter(|&(b, p)| !receipt_holds(b, p, 0))
            .count();
        assert_eq!(zero_fails, 32_640); // a function that returns zero
    }

    #[test]
    fn boundaries() {
        assert_eq!(debit_v1(1, 1), 1); // records the bug
        assert_eq!(try_debit(1, 1), Some(0));
        assert!(fits(0, 0) && fits(255, 255) && !fits(0, 1));
        assert_eq!(try_debit_with_fee(255, 255), None);
        assert_eq!(try_debit_with_fee(5, 4), Some(0));
        assert_eq!(midpoint(u32::MAX - 1, u32::MAX), u32::MAX - 1);
    }
}
