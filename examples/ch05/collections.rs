// The three collections met every day: Vec, String and HashMap.
use std::collections::HashMap;

fn main() {
    let mut queue = vec![3, 5, 8];
    queue.push(13);
    queue.retain(|&pages| pages != 5);
    for pages in &mut queue {
        *pages += 1; // change elements in place
    }
    let last = queue.pop();
    println!("{queue:?}, last {last:?}, tenth {:?}", queue.get(9));

    let owner = String::from("Zoë");
    println!("{} bytes, {} chars", owner.len(), owner.chars().count());
    println!("bytes 0..2 = {:?}, bytes 0..3 = {:?}", owner.get(0..2), owner.get(0..3));
    let label = format!("{owner}: {} jobs", queue.len());
    println!("{label}");

    let mut pages_by_owner: HashMap<&str, u32> = HashMap::new();
    for (who, pages) in [("ada", 3), ("bo", 2), ("ada", 4)] {
        *pages_by_owner.entry(who).or_insert(0) += pages;
    }
    let mut names: Vec<_> = pages_by_owner.keys().copied().collect();
    names.sort_unstable(); // a HashMap has no order of its own
    for name in names {
        println!("{name} {}", pages_by_owner[name]);
    }
}
