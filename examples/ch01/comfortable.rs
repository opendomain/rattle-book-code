fn debit(available: u8, pages: u8) -> u8 {
    if pages < available {
        available - pages
    } else {
        available
    }
}

#[test]
fn a_typical_job() {
    assert_eq!(debit(8, 3), 5);
}

#[test]
fn a_large_balance() {
    assert_eq!(debit(200, 40), 160);
}

#[test]
fn too_large_a_job_is_left_alone() {
    assert_eq!(debit(3, 4), 3);
}
