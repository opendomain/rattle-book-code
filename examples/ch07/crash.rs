// A crash can happen between any two steps. Which order of steps survives it?
#[derive(Clone, Copy, PartialEq)]
enum Log {
    None,
    Reserved,
    Printed,
    Refunded,
}

struct World {
    balance: i32,
    printed: i32,
    log: Log,
}

type Step = fn(&mut World);

fn reserve(w: &mut World) {
    w.balance -= 12;
}
fn record(w: &mut World) {
    w.log = Log::Reserved;
}
fn print(w: &mut World) {
    w.printed += 12;
}
fn done(w: &mut World) {
    w.log = Log::Printed;
}

fn run(steps: &[Step], crash_after: usize) -> World {
    let mut world = World { balance: 20, printed: 0, log: Log::None };
    for step in steps.iter().take(crash_after) {
        step(&mut world);
    }
    world
}

/// On restart, refund anything reserved that was never marked printed.
fn recover(mut w: World) -> World {
    if w.log == Log::Reserved {
        w.balance += 12;
        w.log = Log::Refunded;
    }
    w
}

fn main() {
    let orders: [(&str, &[Step]); 4] = [
        ("print, then charge", &[print, reserve, done]),
        ("charge, then print", &[reserve, print, done]),
        ("record, charge, print", &[record, reserve, print, done]),
        ("charge, record, print", &[reserve, record, print, done]),
    ];
    for (name, steps) in orders {
        println!("{name}");
        let mut fair = true;
        for crash_after in 0..=steps.len() {
            let w = recover(run(steps, crash_after));
            let (charged, printed) = (20 - w.balance, w.printed);
            let problem = if charged < 0 {
                "paid back money never taken"
            } else if charged < printed {
                "printed free"
            } else if charged > printed {
                "charged, nothing printed"
            } else {
                continue;
            };
            fair = false;
            println!("    crash after {crash_after}: {problem}");
        }
        if fair {
            println!("    no crash point loses anyone anything");
        }
    }
}
