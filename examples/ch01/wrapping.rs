fn wrapping_debit(available: u8, pages: u8) -> u8 {
    available.wrapping_sub(pages)
}

fn receipt_in_bytes(before: u8, pages: u8, after: u8) -> bool {
    after.wrapping_add(pages) == before
}

fn receipt_in_wider_numbers(before: u8, pages: u8, after: u8) -> bool {
    u16::from(after) + u16::from(pages) == u16::from(before)
}

fn main() {
    let after = wrapping_debit(3, 4);
    println!("balance after: {after}");
    println!("byte receipt:  {}", receipt_in_bytes(3, 4, after));
    println!("wide receipt:  {}", receipt_in_wider_numbers(3, 4, after));
}
