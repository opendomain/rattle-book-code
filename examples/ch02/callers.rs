fn debit(available: u8, pages: u8) -> u8 {
    available - pages
}

fn guarded(available: u8, pages: u8) -> Option<u8> {
    if pages <= available {
        Some(debit(available, pages))
    } else {
        None
    }
}

fn lazy(_available: u8, _pages: u8) -> Option<u8> {
    None
}

fn timid(available: u8, pages: u8) -> Option<u8> {
    if pages < available {
        Some(debit(available, pages))
    } else {
        None
    }
}

/// Counts pairs where a caller accepts an oversized job or refuses a fitting one.
fn audit(name: &str, caller: fn(u8, u8) -> Option<u8>) {
    let (mut wrong_accepts, mut wrong_refusals) = (0, 0);
    for b in 0..=255u8 {
        for p in 0..=255u8 {
            match caller(b, p) {
                Some(_) if p > b => wrong_accepts += 1,
                None if p <= b => wrong_refusals += 1,
                _ => {}
            }
        }
    }
    println!("{name:8} accepts too much: {wrong_accepts}  refuses too much: {wrong_refusals}");
}

fn main() {
    audit("guarded", guarded);
    audit("lazy", lazy);
    audit("timid", timid);
}
