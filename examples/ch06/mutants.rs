// Change one comparison in `admit` at a time, and see which sets of cases notice.
type Compare = fn(&i64, &i64) -> bool;

const OPS: [(&str, Compare); 6] = [
    ("<", i64::lt),
    ("<=", i64::le),
    (">", i64::gt),
    (">=", i64::ge),
    ("==", i64::eq),
    ("!=", i64::ne),
];

/// The three comparisons of an `admit`, by position in OPS: empty, large, credit.
type Version = [usize; 3];
const ORIGINAL: Version = [4, 2, 2]; // ==  >  >

fn admit(version: Version, b: i64, p: i64) -> Result<i64, &'static str> {
    let [empty, large, credit] = version.map(|i| OPS[i].1);
    if empty(&p, &0) {
        return Err("Empty");
    }
    if large(&p, &100) {
        return Err("TooLarge");
    }
    if credit(&p, &b) {
        return Err("NoCredit");
    }
    Ok(b - p)
}

fn main() {
    let mut mutants = Vec::new();
    for (position, name) in ["empty", "large", "credit"].iter().enumerate() {
        for (symbol, (text, _)) in OPS.iter().enumerate() {
            if symbol != ORIGINAL[position] {
                let mut changed = ORIGINAL;
                changed[position] = symbol;
                let label = format!("{name} {} -> {text}", OPS[ORIGINAL[position]].0);
                mutants.push((label, changed));
            }
        }
    }

    let typical = vec![(50, 10), (10, 50), (200, 150), (5, 0)];
    let edges = vec![(50, 0), (50, 1), (50, 50), (50, 51), (200, 100), (200, 101)];
    let every = (0..256).flat_map(|b| (0..256).map(move |p| (b, p))).collect();
    for (label, cases) in
        [("4 typical cases", typical), ("6 edge cases", edges), ("all 65536", every)]
    {
        let alive: Vec<&String> = mutants
            .iter()
            .filter(|(_, v)| cases.iter().all(|&(b, p)| admit(*v, b, p) == admit(ORIGINAL, b, p)))
            .map(|(name, _)| name)
            .collect();
        let caught = mutants.len() - alive.len();
        println!("{label:16} {caught:2} of {} mutants caught", mutants.len());
        for name in alive {
            println!("{:19}survived: {name}", "");
        }
    }
}
