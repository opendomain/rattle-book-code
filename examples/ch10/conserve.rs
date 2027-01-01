// Do pages go missing? Try every sequence of five commands on a ledger of two jobs.
use std::collections::BTreeMap;

#[derive(Clone, Default)]
struct Ledger {
    available: u32,
    held: BTreeMap<u32, u32>, // job id -> pages
    spent: u32,
}

#[derive(Clone, Copy)]
enum Command {
    Submit(u32, u32),
    Settle(u32),
    Release(u32),
}

fn run(ledger: &mut Ledger, command: Command) {
    match command {
        Command::Submit(id, pages) => {
            if pages <= ledger.available && !ledger.held.contains_key(&id) {
                ledger.available -= pages;
                ledger.held.insert(id, pages);
            }
        }
        Command::Settle(id) => ledger.spent += ledger.held.remove(&id).unwrap_or(0),
        Command::Release(id) => ledger.available += ledger.held.remove(&id).unwrap_or(0),
    }
}

fn total(ledger: &Ledger) -> u32 {
    ledger.available + ledger.held.values().sum::<u32>() + ledger.spent
}

fn explore(ledger: &Ledger, commands: &[Command], depth: u32, runs: &mut u32) {
    assert_eq!(total(ledger), 10, "pages were made or lost");
    if depth == 0 {
        *runs += 1;
        return;
    }
    for &command in commands {
        let mut next = ledger.clone();
        run(&mut next, command);
        explore(&next, commands, depth - 1, runs);
    }
}

fn main() {
    use Command::*;
    let commands = [Submit(1, 4), Submit(2, 7), Settle(1), Settle(2), Release(1), Release(2)];
    let start = Ledger { available: 10, ..Ledger::default() };
    let mut runs = 0;
    explore(&start, &commands, 5, &mut runs);
    println!("{runs} sequences, 10 pages accounted for in each");
}
