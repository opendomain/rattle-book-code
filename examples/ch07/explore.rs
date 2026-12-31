// Try every sequence of events, and report the shortest one that breaks a rule.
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

type World = (State, u32, u32); // state, pages held, pages charged

const EVENTS: [&str; 6] = ["reserve", "jam", "cancel", "printed", "retry", "crash_recover"];

/// None means the event is not allowed here.
fn step((state, held, charged): World, event: &str, bug: &str) -> Option<World> {
    Some(match (event, state) {
        ("reserve", New) => (Reserved, 12, charged),
        ("printed", Reserved) => (Done, 0, charged + held),
        ("jam", Reserved) => (Jammed, held, charged),
        ("retry", Jammed) => {
            let held = if bug == "reserve again" { held + 12 } else { held };
            (Reserved, held, charged)
        }
        ("cancel", Reserved | Jammed) => {
            let held = if bug == "forget release" { held } else { 0 };
            (Cancelled, held, charged)
        }
        ("cancel", Done) if bug == "cancel after done" => (Cancelled, 0, 0),
        ("crash_recover", Reserved | Jammed) => (Cancelled, 0, charged),
        _ => return None,
    })
}

type Rule = (&'static str, fn(World) -> bool);

const RULES: [Rule; 3] = [
    ("never hold more than the job", |(_, held, _)| held <= 12),
    ("finished jobs hold nothing", |(s, held, _)| !matches!(s, Done | Cancelled) || held == 0),
    ("charge is all or nothing", |(_, _, charged)| charged == 0 || charged == 12),
];

fn explore(bug: &str) -> String {
    let start: World = (New, 0, 0);
    let mut queue = VecDeque::from([(start, Vec::<&str>::new())]);
    let mut seen = HashSet::from([start]);
    while let Some((world, path)) = queue.pop_front() {
        for (name, rule) in RULES {
            if !rule(world) {
                return format!("breaks '{name}' after {}", path.join(" > "));
            }
        }
        if path.contains(&"printed") && world.2 == 0 {
            return format!("printed but not charged after {}", path.join(" > "));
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
