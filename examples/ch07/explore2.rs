// The same search, with "was it ever printed?" remembered as part of the state.
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum State {
    New,
    Reserved,
    Jammed,
    Done,
    Cancelled,
}
use State::*;

type World = (State, u32, u32, bool); // ... and whether anything was ever printed

const EVENTS: [&str; 6] = ["reserve", "jam", "cancel", "printed", "retry", "crash_recover"];

/// None means the event is not allowed here.
fn step((state, held, charged, printed): World, event: &str, bug: &str) -> Option<World> {
    Some(match (event, state) {
        ("reserve", New) => (Reserved, 12, charged, printed),
        ("printed", Reserved) => (Done, 0, charged + held, true),
        ("jam", Reserved) => (Jammed, held, charged, printed),
        ("retry", Jammed) => {
            let held = if bug == "reserve again" { held + 12 } else { held };
            (Reserved, held, charged, printed)
        }
        ("cancel", Reserved | Jammed) => {
            let held = if bug == "forget release" { held } else { 0 };
            (Cancelled, held, charged, printed)
        }
        ("cancel", Done) if bug == "cancel after done" => (Cancelled, 0, 0, printed),
        ("crash_recover", Reserved | Jammed) => (Cancelled, 0, charged, printed),
        _ => return None,
    })
}

type Rule = (&'static str, fn(World) -> bool);

const RULES: [Rule; 3] = [
    ("never hold more than the job", |(_, held, _, _)| held <= 12),
    ("finished jobs hold nothing", |(s, held, _, _)| !matches!(s, Done | Cancelled) || held == 0),
    ("printed pages stay charged", |(_, _, charged, printed)| !printed || charged == 12),
];

fn explore(bug: &str) -> String {
    let start: World = (New, 0, 0, false);
    let mut queue = VecDeque::from([(start, Vec::<&str>::new())]);
    let mut seen = HashSet::from([start]);
    while let Some((world, path)) = queue.pop_front() {
        for (name, rule) in RULES {
            if !rule(world) {
                return format!("breaks '{name}' after {}", path.join(" > "));
            }
        }
        for event in EVENTS {
            if let Some(after) = step(world, event, bug)
                && seen.insert(after)
            {
                let mut longer = path.clone();
                longer.push(event);
                queue.push_back((after, longer));
            }
        }
    }
    format!("no rule broken in {} reachable situations", seen.len())
}

fn main() {
    for bug in ["as designed", "forget release", "reserve again", "cancel after done"] {
        println!("{bug:18} {}", explore(bug));
    }
}
