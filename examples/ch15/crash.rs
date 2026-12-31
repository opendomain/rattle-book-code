// The process can die between any two steps. Then the client retries.
use std::collections::BTreeSet;

#[derive(Default)]
struct State {
    charges: u32,
    recorded: bool,
}

type Step = fn(&mut State);

fn charge(s: &mut State) {
    s.charges += 1;
}

fn record(s: &mut State) {
    s.recorded = true;
}

fn both(s: &mut State) {
    charge(s); // one transaction: all or nothing
    record(s);
}

fn attempt(state: &mut State, steps: &[Step], crash_after: usize) {
    if state.recorded {
        return;
    }
    for (number, step) in (1..).zip(steps) {
        step(state);
        if number == crash_after {
            return;
        }
    }
}

fn main() {
    let designs: [(&str, &[Step]); 3] = [
        ("charge, then record", &[charge, record]),
        ("record, then charge", &[record, charge]),
        ("one transaction", &[both]),
    ];
    for (name, steps) in designs {
        let mut results = BTreeSet::new();
        for crash_after in 0..=steps.len() {
            // 0 = no crash
            let mut state = State::default();
            attempt(&mut state, steps, crash_after);
            attempt(&mut state, steps, 0); // the retry
            results.insert(state.charges);
        }
        let results: Vec<u32> = results.into_iter().collect();
        println!("{name:22} charges after a retry can be: {results:?}");
    }
}
