// A string slice is cut at byte positions, and not every byte starts a character.
fn main() {
    let owner = "Zoë";
    println!("{} bytes, {} characters", owner.len(), owner.chars().count());
    println!("{:?}", owner.get(0..2));
    println!("{:?}", owner.get(0..3)); // byte 3 is inside the last letter
    let cut = std::panic::catch_unwind(|| owner[0..3].len());
    println!("indexing there panics: {}", cut.is_err());
}
