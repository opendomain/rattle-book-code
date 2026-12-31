fn debit(available: u8, pages: u8) -> u8 {
    if pages < available {
        available - pages
    } else {
        available
    }
}

#[test]
fn the_last_page_is_charged() {
    assert_eq!(debit(1, 1), 0);
}
