//! `cargo run` walks through the stages in order.
use printshop::s10_shipping::*;
use printshop::{s01_pages::*, s02_jobs::*, s03_ownership::*, s05_reasoning::*};
use printshop::{s06_requests::*, s07_printer::*, s08_concurrency::*, s09_lowlevel::*};

// == Build pipeline and Rust dialect ==
// == Why now, limits of the promise ==
fn main() -> std::io::Result<()> {
    println!(
        "1  debit(1,1): buggy {} fixed {:?}",
        debit_v1(1, 1),
        try_debit(1, 1)
    );
    println!("1  midpoint {}", midpoint(2, 8));

    let job = Job { owner: 7, pages: 3 };
    println!(
        "2  {} ({}) -> {:?}",
        describe(&job),
        label(State::Queued),
        admit(2, job.pages)
    );

    let mut queue = Vec::new();
    submit(&mut queue, job);
    add_page(&mut queue[0]);
    println!("3  head {:?}", peek(&queue));

    let mut shop = Shop::new(20);
    println!("4  ledger {:?}", shop.ledger);
    println!(
        "5  big jobs {} total {}",
        count_above(&[1, 3, 5], 2),
        total(&[3, 4])
    );

    let first = shop.submit(RequestId(1), 4);
    let again = shop.submit(RequestId(1), 4);
    println!("6  {first:?} then {again:?}");

    let reply = print_reserved(&mut Fake { reply: Reply::Done }, &mut shop.ledger, 1);
    print!("7  {reply:?}: ");
    report(&mut std::io::stdout(), &shop.ledger)?;

    let mut pages = 0;
    println!(
        "8  finished {} id {}",
        poll_times(add_page_later(&mut pages), 2),
        next_id()
    );
    println!("9  byte {:?} abs {:?}", checked_byte(b"A", 0), c_abs(-2));
    println!(
        "10 counter {:?} boundary ok {}",
        next_small(255),
        last_page_is_spendable()
    );
    let mut account = Account::new(1);
    charge_once(&mut account, 1);
    charge_once(&mut account, 1); // the retry takes nothing more
    println!("11 charged twice, balance {}", account.balance());
    Ok(())
}
