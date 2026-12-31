// Test a candidate loop invariant the way a proof would: on EVERY state that
// satisfies it, not only on the states that real runs reach.
const LIMIT: u8 = 1;

/// A way of being part-way: a list, how much is left, and any counter value.
#[derive(Clone, Copy)]
struct State<'a> {
    xs: &'a [u8],
    left: &'a [u8],
    count: usize,
}

fn big(xs: &[u8]) -> usize {
    xs.iter().filter(|&&x| x > LIMIT).count()
}

fn visited(s: State) -> usize {
    s.xs.len() - s.left.len()
}

fn step(s: State) -> State {
    State { left: &s.left[1..], count: s.count + usize::from(s.left[0] > LIMIT), ..s }
}

fn lists() -> Vec<Vec<u8>> {
    let mut all = vec![vec![]];
    let mut longest = all.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|list: &Vec<u8>| (0..3).map(move |x| [list.as_slice(), &[x]].concat()))
            .collect();
        all.extend(longest.clone());
    }
    all
}

fn main() {
    let lists = lists();
    let mut states = Vec::new();
    for xs in &lists {
        for done in 0..=xs.len() {
            for count in 0..8 {
                states.push(State { xs, left: &xs[done..], count });
            }
        }
    }
    let candidates: [(&str, fn(State) -> bool); 5] = [
        ("count ≤ len", |s| s.count <= s.xs.len()),
        ("count ≤ visited", |s| s.count <= visited(s)),
        ("count = big(visited)", |s| s.count == big(&s.xs[..visited(s)])),
        ("count + big(left) = big(all)", |s| s.count + big(s.left) == big(s.xs)),
        ("count = big(all)", |s| s.count == big(s.xs)),
    ];
    let word = |holds| if holds { "yes" } else { "NO" };
    println!("{:30}{:>7}{:>7}{:>14}", "invariant", "start", "kept", "gives result");
    for (name, inv) in candidates {
        let start = lists.iter().all(|xs| inv(State { xs, left: xs, count: 0 }));
        let kept = states
            .iter()
            .filter(|&&s| !s.left.is_empty() && inv(s))
            .all(|&s| inv(step(s)));
        let post = states
            .iter()
            .filter(|&&s| s.left.is_empty() && inv(s))
            .all(|&s| s.count == big(s.xs));
        println!("{name:30}{:>7}{:>7}{:>14}", word(start), word(kept), word(post));
    }
}
