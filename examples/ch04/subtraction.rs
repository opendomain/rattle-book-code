// One claim, three meanings of minus. The fact "first fits" has been dropped.
// Claim: if first > 0 and second <= available - first, then first + second <= available.
fn counterexample(minus: fn(u8, u8) -> Option<i32>) -> Option<(u8, u8, u8)> {
    for available in 0..=20u8 {
        for first in 1..=20u8 {
            for second in 0..=20u8 {
                let fits = minus(available, first).is_some_and(|rest| i32::from(second) <= rest);
                if fits && u32::from(first) + u32::from(second) > u32::from(available) {
                    return Some((available, first, second));
                }
            }
        }
    }
    None
}

fn main() {
    let whole: fn(u8, u8) -> Option<i32> = |a, b| Some(i32::from(a) - i32::from(b));
    let natural: fn(u8, u8) -> Option<i32> = |a, b| Some(i32::from(a.saturating_sub(b)));
    let wrapping: fn(u8, u8) -> Option<i32> = |a, b| Some(i32::from(a.wrapping_sub(b)));
    let checked: fn(u8, u8) -> Option<i32> = |a, b| a.checked_sub(b).map(i32::from);
    let kinds = [
        ("whole numbers", whole),
        ("natural numbers", natural),
        ("wrapping u8", wrapping),
        ("checked u8", checked),
    ];
    for (name, minus) in kinds {
        match counterexample(minus) {
            None => println!("{name:16} no counterexample up to 20"),
            Some((a, f, s)) => println!("{name:16} available={a} first={f} second={s}"),
        }
    }
}
