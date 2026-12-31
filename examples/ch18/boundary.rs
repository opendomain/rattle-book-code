// A byte-sized interface, called the way a careless foreign caller would.
#[unsafe(no_mangle)]
pub extern "C" fn debit(available: u8, pages: u8) -> i16 {
    available.checked_sub(pages).map_or(-1, i16::from)
}

fn main() {
    // The caller holds ordinary integers. `as u8` is the narrowing that C does
    // without being asked: it keeps the low eight bits.
    for (available, pages) in [(10, 3), (10, 11), (261, 1), (10, 257), (10, -1_i32)] {
        let answer = debit(available as u8, pages as u8);
        println!("caller asks debit({available:3}, {pages:3}) -> {answer}");
    }
}
