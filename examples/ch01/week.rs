// One customer's week with the original debit function.
fn original(balance: u8, pages: u8) -> u8 {
    if pages < balance { balance - pages } else { balance }
}

fn main() {
    let mut balance: u8 = 40;
    let (mut printed, mut charged) = (0u32, 0u32);
    for (day, pages) in (1..).zip([12, 18, 10, 10, 10, 10, 10]) {
        if pages > balance {
            println!("day {day}: {pages:2} pages refused, balance {balance}");
            continue;
        }
        let after = original(balance, pages);
        printed += u32::from(pages);
        charged += u32::from(balance - after);
        println!("day {day}: {pages:2} pages printed, balance {balance:2} -> {after:2}");
        balance = after;
    }
    println!("printed {printed} pages, paid for {charged}");
}
