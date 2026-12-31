// A 4-page job. What really happens at the device is hidden from the program.
#[derive(Clone, Copy, PartialEq)]
enum Heard {
    Done,
    Refused,
    Timeout,
}

/// (pages out, pages paid, pages held) after the program has reacted.
type Strategy = fn(u32, Heard) -> (u32, u32, u32);

fn paid(heard: Heard) -> u32 {
    if heard == Heard::Done { 4 } else { 0 }
}

/// Treat silence as failure.
fn refund(printed: u32, heard: Heard) -> (u32, u32, u32) {
    (printed, paid(heard), 0)
}

/// Send again after silence; the second try succeeds.
fn resend(printed: u32, heard: Heard) -> (u32, u32, u32) {
    if heard == Heard::Timeout {
        return (printed + 4, 4, 0);
    }
    (printed, paid(heard), 0)
}

/// Keep the pages reserved until someone finds out.
fn hold(printed: u32, heard: Heard) -> (u32, u32, u32) {
    if heard == Heard::Timeout {
        return (printed, 0, 4);
    }
    (printed, paid(heard), 0)
}

fn main() {
    // (what the device did, what the program hears)
    let scenarios = [
        ("printed, reply arrives", (4, Heard::Done)),
        ("refused, reply arrives", (0, Heard::Refused)),
        ("printed, reply lost", (4, Heard::Timeout)),
        ("nothing printed, silent", (0, Heard::Timeout)),
        ("jam after 2, silent", (2, Heard::Timeout)),
    ];
    let strategies: [(&str, Strategy); 3] =
        [("refund", refund), ("resend", resend), ("hold", hold)];
    print!("{:26}", "what happened");
    for (name, _) in strategies {
        print!("{name:>24}");
    }
    println!();
    for (name, (printed, heard)) in scenarios {
        print!("{name:26}");
        for (_, strategy) in strategies {
            let (out, paid, held) = strategy(printed, heard);
            let mut cell = format!("{out} out, {paid} paid");
            if held > 0 {
                cell.push_str(&format!(", {held} held"));
            }
            print!("{cell:>24}");
        }
        println!();
    }
}
