// Decide whether a build run may be reported as verified.
struct Run {
    exit: i32,
    build_file: &'static str,
    controls: Vec<(&'static str, i32, &'static str)>, // name, status, message
}

fn proofs_off(build_file: &str) -> bool {
    build_file.lines().any(|line| {
        let code = line.split('#').next().unwrap_or(""); // drop comments
        let code: String = code.split_whitespace().collect();
        ["proved=False", "PROVED=False", "unproved"].iter().any(|off| code.contains(off))
    })
}

/// Return every reason not to call this run verified.
fn decide(run: &Run) -> Vec<String> {
    let mut reasons = Vec::new();
    if run.exit != 0 {
        reasons.push("build failed".to_string());
    }
    if proofs_off(run.build_file) {
        reasons.push("proofs switched off".to_string());
    }
    for &(name, status, message) in &run.controls {
        if status == 0 {
            reasons.push(format!("control {name} passed"));
        } else if !message.contains("not proved") {
            reasons.push(format!("control {name} failed for another reason"));
        }
    }
    if run.controls.is_empty() {
        reasons.push("no control was run".to_string());
    }
    reasons
}

fn good() -> Run {
    Run {
        exit: 0,
        build_file: "PROVED = True  # was PROVED = False",
        controls: vec![("debit", 1, "goal not proved")],
    }
}

fn main() {
    let runs = [
        ("clean run", good()),
        ("binary left over", Run { exit: 1, ..good() }),
        ("proofs off", Run { build_file: "PROVED=False", ..good() }),
        ("control passes", Run { controls: vec![("debit", 0, "")], ..good() }),
        ("typo in control", Run { controls: vec![("debit", 1, "unknown crate")], ..good() }),
        ("no controls", Run { controls: vec![], ..good() }),
    ];
    for (name, run) in runs {
        let reasons = decide(&run);
        let verdict = if reasons.is_empty() { "VERIFIED".to_string() } else { reasons.join(", ") };
        println!("{name:17} {verdict}");
    }
}
