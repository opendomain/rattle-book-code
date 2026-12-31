use std::hint::black_box;

fn debit(available: u8, pages: u8) -> u8 {
    debug_assert!(pages <= available, "caller must admit the job first");
    available.wrapping_sub(pages)
}

fn main() {
    println!("balance after: {}", debit(black_box(3), black_box(4)));
}
