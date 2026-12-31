// Which second presses does the precondition forbid?
fn requires(balance: u32, pages: u32) -> bool {
    balance + pages < 256
}

fn main() {
    let first_presses: Vec<(u32, u32)> = (0..256)
        .flat_map(|balance| (1..256).map(move |pages| (balance, pages)))
        .filter(|&(balance, pages)| requires(balance, pages))
        .collect();
    // The first press is allowed. Is the second?
    let blocked: Vec<_> = first_presses
        .iter()
        .filter(|&&(balance, pages)| !requires(balance + pages, pages))
        .collect();
    println!("first press allowed for {} cases", first_presses.len());
    let (balance, pages) = blocked[0];
    println!(
        "second press then forbidden in {} of them, e.g. balance {balance}, pages {pages}",
        blocked.len()
    );
}
