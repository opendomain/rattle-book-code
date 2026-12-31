// Two workers receive the same request. Try every order in which their steps can run.
#[derive(Default)]
struct Shared {
    seen: bool,
    charges: u32,
}

/// What one worker remembers: whether the request looked new.
type Step = fn(&mut Shared, &mut bool);

fn look(shared: &mut Shared, new: &mut bool) {
    *new = !shared.seen;
}

fn act(shared: &mut Shared, new: &mut bool) {
    if *new {
        shared.charges += 1;
        shared.seen = true;
    }
}

fn look_and_claim(shared: &mut Shared, new: &mut bool) {
    *new = !shared.seen;
    shared.seen = true;
}

fn run(order: &[usize], steps: &[Step]) -> u32 {
    let mut shared = Shared::default();
    let mut local = [false; 2];
    let mut position = [0; 2];
    for &who in order {
        steps[position[who]](&mut shared, &mut local[who]);
        position[who] += 1;
    }
    shared.charges
}

/// Every interleaving of two workers that each take `n` steps.
fn every_order(n: usize) -> Vec<Vec<usize>> {
    (0..1u32 << (2 * n))
        .filter(|bits| bits.count_ones() as usize == n)
        .map(|bits| (0..2 * n).map(|i| (bits >> i & 1) as usize).collect())
        .collect()
}

fn main() {
    let designs: [(&str, [Step; 2]); 2] = [
        ("check, then act", [look, act]),
        ("claim in one step", [look_and_claim, act]),
    ];
    for (name, steps) in designs {
        let orders = every_order(steps.len());
        let twice = orders.iter().filter(|order| run(order, &steps) == 2).count();
        println!("{name:20} {twice} of {} orders charge twice", orders.len());
    }
}
