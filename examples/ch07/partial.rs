#[derive(Debug)]
struct Short;

fn charge_group(balances: &mut [u8], pages: u8) -> Result<(), Short> {
    for b in balances.iter_mut() {
        *b = b.checked_sub(pages).ok_or(Short)?;      // leaves early, half done
    }
    Ok(())
}

fn charge_group_checked(balances: &mut [u8], pages: u8) -> Result<(), Short> {
    if balances.iter().any(|&b| b < pages) {          // decide first
        return Err(Short);
    }
    for b in balances.iter_mut() {                    // then change
        *b -= pages;
    }
    Ok(())
}

fn main() {
    for (name, f) in [("write as you go", charge_group as fn(&mut [u8], u8) -> _),
                      ("check, then write", charge_group_checked)] {
        let mut balances = [30, 25, 5, 40];
        let result = f(&mut balances, 10);
        println!("{name:18} {result:?} {balances:?}");
    }
}
