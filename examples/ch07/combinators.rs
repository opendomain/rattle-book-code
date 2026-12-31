fn find_balance(owner: u32) -> Option<u8> {
    match owner { 7 => Some(20), 8 => Some(0), _ => None }
}

fn main() {
    for owner in [7, 8, 9] {
        let b = find_balance(owner);
        println!("customer {owner}: {b:?}");
        println!("    map:       {:?}", b.map(|n| u32::from(n) * 5));
        println!("    and_then:  {:?}", b.and_then(|n| n.checked_sub(12)));
        println!("    filter:    {:?}", b.filter(|&n| n > 0));
        println!("    unwrap_or: {}", b.unwrap_or(0));
        println!("    ok_or:     {:?}", b.ok_or("no account"));
    }
}
