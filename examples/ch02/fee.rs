fn main() {
    let (mut overflowed, mut disagree) = (0, 0);
    for available in 0..=255u8 {
        for pages in 0..=255u8 {
            // The rule, in numbers too wide to overflow.
            let meant = u16::from(pages) + 1 <= u16::from(available);
            match pages.checked_add(1) {
                Some(total) => disagree += u32::from((total <= available) != meant),
                None => overflowed += 1,
            }
            // Another way to write the same question.
            assert_eq!(pages < available, meant);
        }
    }
    println!("`pages + 1 <= available` overflows on {overflowed} pairs");
    println!("where it does not overflow it is wrong on {disagree} pairs");
    println!("`pages < available` agrees with the rule on every pair");
}
