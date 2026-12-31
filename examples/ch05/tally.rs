use std::collections::BTreeMap;

fn main() {
    let lines = ["7 12", "3 40", "7 5", "nine 4", "3 250"];
    let mut used: BTreeMap<u32, u32> = BTreeMap::new();
    let mut rejected = Vec::new();
    for line in lines {
        let parsed = line.split_once(' ').and_then(|(owner, pages)| {
            Some((owner.parse::<u32>().ok()?, pages.parse::<u8>().ok()?))
        });
        match parsed {
            Some((owner, pages)) => *used.entry(owner).or_insert(0) += u32::from(pages),
            None => rejected.push(line),
        }
    }
    println!("used:     {used:?}");
    println!("rejected: {rejected:?}");
}
