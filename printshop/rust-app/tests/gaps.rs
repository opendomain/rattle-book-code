// Tests written after mutation testing showed changes that nothing noticed.
use printshop::s05_reasoning::count_above;
use printshop::s06_requests::{Outcome, RequestId, Shop};

#[test]
fn a_refused_request_stays_refused_on_retry() {
    let mut shop = Shop::new(5);
    assert_eq!(shop.submit(RequestId(1), 9), Outcome::Refused);
    assert_eq!(shop.submit(RequestId(1), 9), Outcome::Refused);
}

#[test]
fn a_refused_id_cannot_be_reused_for_another_job() {
    let mut shop = Shop::new(5);
    assert_eq!(shop.submit(RequestId(1), 9), Outcome::Refused);
    assert_eq!(shop.submit(RequestId(1), 2), Outcome::Conflict);
}

#[test]
fn submit_applies_the_admission_rules() {
    let mut shop = Shop::new(200);
    assert_eq!(shop.submit(RequestId(1), 0), Outcome::Refused);
    assert_eq!(shop.submit(RequestId(2), 101), Outcome::Refused);
    assert_eq!(shop.submit(RequestId(3), 100), Outcome::Accepted);
    assert_eq!(shop.ledger.model(), (100, 100));
}

#[test]
fn a_job_exactly_at_the_limit_is_not_above_it() {
    assert_eq!(count_above(&[10, 11], 10), 1);
}

#[test]
fn c_abs_refuses_the_one_input_c_cannot_take() {
    assert_eq!(printshop::s09_lowlevel::c_abs(-2), Some(2));
    assert_eq!(printshop::s09_lowlevel::c_abs(i32::MIN), None);
}
