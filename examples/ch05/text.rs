fn main() {
    let name = "Zoë's café";
    println!("bytes: {}, characters: {}", name.len(), name.chars().count());
    println!("get(0..2): {:?}", name.get(0..2));
    println!("get(0..3): {:?}", name.get(0..3));
    println!("third character: {:?}", name.chars().nth(2));

    let mut owned = String::from(name);
    owned.push_str(", table 4");
    println!("{owned}");

    let pages: Vec<u8> = vec![3, 12, 250, 0];
    let big = pages.iter().filter(|&&p| p > 10);
    println!("nothing has run yet; now: {}", big.count());
    println!("get(9): {:?}", pages.get(9));
    let shares: Vec<u32> = pages.iter().map(|&p| 120 / u32::from(p.max(1))).collect();
    println!("shares: {shares:?}");
    let total = pages.iter().try_fold(0u8, |acc, &p| acc.checked_add(p));
    println!("total in a byte: {total:?}");
    let wide: u32 = pages.iter().map(|&p| u32::from(p)).sum();
    println!("total widened:   {wide}");
}
