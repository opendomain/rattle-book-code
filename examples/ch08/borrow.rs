#[derive(Debug)]
struct Account { balance: u8, jobs: Vec<u8> }

fn transfer(from: &mut u8, to: &mut u8, n: u8) -> bool {
    match (from.checked_sub(n), to.checked_add(n)) {
        (Some(f), Some(t)) => { *from = f; *to = t; true }
        _ => false,
    }
}

fn main() {
    let mut balances = [20u8, 5];
    let [x, y] = &mut balances;               // two disjoint borrows
    println!("transfer: {}", transfer(x, y, 12));
    println!("balances: {balances:?}");

    let (left, right) = balances.split_at_mut(1);
    transfer(&mut right[0], &mut left[0], 1);
    println!("balances: {balances:?}");

    let mut acct = Account { balance: 30, jobs: vec![4, 9] };
    for &pages in &acct.jobs {               // reads one field ...
        acct.balance -= pages;               // ... while writing another
    }
    println!("{acct:?}");

    let pending = std::mem::take(&mut acct.jobs);   // take it, leave an empty list
    println!("taken {pending:?}, left {:?}", acct.jobs);
}
