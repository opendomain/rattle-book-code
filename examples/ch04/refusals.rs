fn main() {
    let balance: u8 = std::hint::black_box(0);
    let pages: u8 = std::hint::black_box(1);
    println!("checked:    {:?}", balance.checked_sub(pages));
    println!("wrapping:   {}", balance.wrapping_sub(pages));
    println!("saturating: {}", balance.saturating_sub(pages));
    let (value, overflowed) = balance.overflowing_sub(pages);
    println!("overflowing: {value}, {overflowed}");
}
