fn admit(balance: u8, pages: u8) -> Option<u8> {
    balance.checked_sub(pages)
}

fn main() {
    let mut stored = 20u8;

    // Two requests read the balance before either writes it back.
    let seen_by_first = stored;
    let seen_by_second = stored;

    if let Some(left) = admit(seen_by_first, 15) {
        stored = left;
        println!("first job accepted, stored {stored}");
    }
    if let Some(left) = admit(seen_by_second, 15) {
        stored = left;
        println!("second job accepted, stored {stored}");
    }
    println!("pages printed: 30, pages charged: {}", 20 - stored);
}
