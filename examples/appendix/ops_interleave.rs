// Try every order in which the steps of two workers can run.
#[derive(Clone, Copy)]
struct World { balance: i32, seen: [i32; 2], next: [usize; 2] }

/// Each worker wants 8 pages out of 10. Two steps: look, then take.
fn step(w: &mut World, who: usize, atomic: bool) {
    if atomic {
        if w.balance >= 8 { w.balance -= 8; }
        w.next[who] = 2;
    } else if w.next[who] == 0 {
        w.seen[who] = w.balance;
        w.next[who] = 1;
    } else {
        if w.seen[who] >= 8 { w.balance -= 8; }
        w.next[who] = 2;
    }
}

/// Returns (schedules run, schedules that ended below zero).
fn explore(w: World, atomic: bool) -> (u32, u32) {
    if w.next == [2, 2] { return (1, u32::from(w.balance < 0)); }
    let mut total = (0, 0);
    for who in 0..2 {
        if w.next[who] < 2 {
            let mut after = w;
            step(&mut after, who, atomic);
            let (all, bad) = explore(after, atomic);
            total = (total.0 + all, total.1 + bad);
        }
    }
    total
}

fn main() {
    let start = World { balance: 10, seen: [0; 2], next: [0; 2] };
    for atomic in [false, true] {
        let (all, bad) = explore(start, atomic);
        println!("atomic={atomic}: {all} schedules, {bad} overdraw");
    }
}

#[test]
fn only_the_split_version_can_overdraw() {
    let start = World { balance: 10, seen: [0; 2], next: [0; 2] };
    assert!(explore(start, false).1 > 0);
    assert_eq!(explore(start, true).1, 0);
}
