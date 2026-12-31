// charge_once requires pages ≤ balance on every call. When does that block the retry?
fn main() {
    let (mut blocked, mut allowed) = (0, 0);
    for balance in 0..256 {
        for pages in 1..=balance {
            // first call permitted
            allowed += 1;
            if pages > balance - pages {
                blocked += 1; // the identical second call
            }
        }
    }
    println!("{blocked} of {allowed} permitted first charges cannot be retried");
    println!("smallest example: balance 1, pages 1");
}
