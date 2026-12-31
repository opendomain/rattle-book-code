// A tiny goal checker: try every byte input, and report the first that breaks a claim.
pub type Fact = fn(&[i64]) -> bool; // one value for each name, in order

pub fn check(goal: &str, names: &[&str], facts: &[Fact], claim: Fact) -> String {
    let mut values = vec![0i64; names.len()];
    let mut cases = 0u64;
    loop {
        if facts.iter().all(|fact| fact(&values)) {
            cases += 1;
            if !claim(&values) {
                let found: Vec<String> = names
                    .iter()
                    .zip(&values)
                    .map(|(name, value)| format!("'{name}': {value}"))
                    .collect();
                return format!("{goal:28} FALSE   counterexample {{{}}}", found.join(", "));
            }
        }
        // Count upwards like an odometer: the last value turns fastest.
        let Some(turn) = values.iter().rposition(|&v| v < 255) else { break };
        values[turn] += 1;
        values[turn + 1..].fill(0);
    }
    if cases == 0 {
        format!("{goal:28} EMPTY   no input satisfies the facts")
    } else {
        format!("{goal:28} holds   on {cases} cases")
    }
}
