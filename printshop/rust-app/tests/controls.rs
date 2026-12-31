// == #[test] functions ==
use printshop::s01_pages::{debit_v1, receipt_holds};

#[test]
fn zero_job() {
    assert!(receipt_holds(5, 0, debit_v1(5, 0)));
}

// == Failing controls ==
/// The checker itself must be able to say no.
#[test]
fn checker_rejects_the_buggy_debit() {
    assert!(!receipt_holds(1, 1, debit_v1(1, 1)));
}

// == Independent check ==
#[test]
fn through_the_public_interface() {
    assert_eq!(printshop::s09_lowlevel::printshop_debit(9, 4), 5);
}

// == A broken variant ==
#[test]
#[cfg(debug_assertions)]
#[should_panic]
fn unchecked_subtraction_fails() {
    let _ = std::hint::black_box(0u8) - std::hint::black_box(1u8);
}

// == Goals and known facts ==
// == First proof ==
#[test]
fn max_is_at_least_both() {
    for x in 0..=255u8 {
        for y in 0..=255u8 {
            assert!(x.max(y) >= x && x.max(y) >= y);
        }
    }
}
