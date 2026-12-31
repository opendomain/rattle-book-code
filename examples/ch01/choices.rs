fn main() {
    let (available, pages): (u8, u8) = (3, 4);
    println!("wrapping_sub:   {}", available.wrapping_sub(pages));
    println!("saturating_sub: {}", available.saturating_sub(pages));
    println!("checked_sub:    {:?}", available.checked_sub(pages));
}
