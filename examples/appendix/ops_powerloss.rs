// Cut the power after every step of a save, and see what is left.
#[derive(Clone, Default)]
struct Disk { file: Option<&'static str>, temp: Option<&'static str>, temp_synced: bool }

#[derive(Clone, Copy)]
enum Step { WriteTemp, Sync, Rename }

fn apply(d: &mut Disk, s: Step) {
    match s {
        Step::WriteTemp => { d.temp = Some("new"); d.temp_synced = false; }
        Step::Sync => d.temp_synced = true,
        // A rename can reach the disk before the data of an unsynced file does.
        Step::Rename => d.file = if d.temp_synced { d.temp } else { Some("") },
    }
}

/// What the file holds if power fails after each number of steps.
fn survive(steps: &[Step]) -> Vec<&'static str> {
    (0..=steps.len()).map(|n| {
        let mut d = Disk { file: Some("old"), ..Disk::default() };
        for &s in &steps[..n] { apply(&mut d, s); }
        d.file.unwrap_or("")
    }).collect()
}

fn main() {
    use Step::*;
    println!("no sync:   {:?}", survive(&[WriteTemp, Rename]));
    println!("with sync: {:?}", survive(&[WriteTemp, Sync, Rename]));
}

#[test]
fn a_synced_save_is_always_old_or_new() {
    use Step::*;
    assert!(survive(&[WriteTemp, Sync, Rename]).iter().all(|&v| v == "old" || v == "new"));
    assert!(survive(&[WriteTemp, Rename]).contains(&""));
}
