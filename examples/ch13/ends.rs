// "for every page from 1 to max" written with a u8 counter.
fn count_up_to(max: u8) -> Option<u32> {
    let mut i: u8 = 1;
    let mut turns = 0;
    while i <= max {
        turns += 1;
        i = i.checked_add(1)?;          // report the overflow instead of wrapping
    }
    Some(turns)
}

fn total(pages: &[u8]) -> Option<u8> {
    pages.iter().try_fold(0u8, |sum, &p| sum.checked_add(p))
}

fn main() {
    for max in [3, 254, 255] {
        println!("max {max:3}: {:?}", count_up_to(max));
    }
    println!("total of [100, 100]:      {:?}", total(&[100, 100]));
    println!("total of [100, 100, 100]: {:?}", total(&[100, 100, 100]));
}
