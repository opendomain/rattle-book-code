use std::hint::black_box;

fn debit(available: u8, pages: u8) -> u8 {
    available - pages
}

fn main() {
    let (available, pages) = (black_box(3), black_box(4));
    println!("balance after: {}", debit(available, pages));
}
