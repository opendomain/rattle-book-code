// Settle every job left "reserved" by a crash, and run recovery twice.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Reserved,
    Printed,
    Refunded,
}

#[derive(Clone, PartialEq)]
struct World {
    balance: u32,
    produced: BTreeSet<u32>,
    jobs: BTreeMap<u32, (u32, State)>, // job id -> pages, state
}

fn recover(world: &mut World, ask_printer: bool) {
    for (id, (pages, state)) in &mut world.jobs {
        if *state != State::Reserved {
            continue;
        }
        if ask_printer && world.produced.contains(id) {
            *state = State::Printed;
        } else {
            world.balance += *pages;
            *state = State::Refunded;
        }
    }
}

fn crashed(produced: bool) -> World {
    World {
        balance: 8,
        produced: if produced { BTreeSet::from([481]) } else { BTreeSet::new() },
        jobs: BTreeMap::from([(481, (12, State::Reserved))]),
    }
}

fn main() {
    for ask in [false, true] {
        for produced in [false, true] {
            let mut w = crashed(produced);
            recover(&mut w, ask);
            let once = w.clone();
            recover(&mut w, ask);
            let state = format!("{:?}", w.jobs[&481].1).to_lowercase();
            println!(
                "ask printer: {ask:<5}  produced: {produced:<5}  -> balance {:2}, {state:8}  \
                 same after a second run: {}",
                w.balance,
                w == once
            );
        }
    }
}
