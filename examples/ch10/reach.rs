// Explore every ledger reachable from a small start, and check the books.
use std::collections::{HashSet, VecDeque};

const CREDIT: u32 = 6;
type State = (u32, u32, u32); // available, reserved, spent

fn operations((available, reserved, spent): State, bug: &str) -> Vec<(String, State)> {
    let mut next = Vec::new();
    for n in 1..=CREDIT {
        if n <= available {
            next.push((format!("reserve {n}"), (available - n, reserved + n, spent)));
        }
        if n <= reserved {
            next.push((format!("settle {n}"), (available, reserved - n, spent + n)));
            let kept = if bug == "release keeps the hold" { reserved } else { reserved - n };
            next.push((format!("release {n}"), (available + n, kept, spent)));
        }
        if bug == "settle any amount" && n > reserved {
            let left = reserved.saturating_sub(n);
            next.push((format!("settle {n}"), (available, left, spent + n)));
        }
    }
    next
}

fn explore(bug: &str) -> String {
    let start: State = (CREDIT, 0, 0);
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, Vec::<String>::new())]);
    while let Some((state, path)) = queue.pop_front() {
        let (available, reserved, spent) = state;
        if available + reserved + spent != CREDIT {
            return format!("books do not balance after {}: {state:?}", path.join(", "));
        }
        for (name, after) in operations(state, bug) {
            if after.2 <= 3 * CREDIT && seen.insert(after) {
                let mut longer = path.clone();
                longer.push(name);
                queue.push_back((after, longer));
            }
        }
    }
    format!("books balance in all {} reachable states", seen.len())
}

fn main() {
    for bug in ["as designed", "release keeps the hold", "settle any amount"] {
        println!("{bug:24} {}", explore(bug));
    }
}
