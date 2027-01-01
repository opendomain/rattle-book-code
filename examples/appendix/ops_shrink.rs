// When a random input fails, look for a smaller one that still fails.
fn pages_to_charge(pages: u32, copies: u32) -> u32 {
    (pages * copies).min(1000) // the bug: a large order is silently cut
}

fn holds(input: (u32, u32)) -> bool {
    pages_to_charge(input.0, input.1) == input.0 * input.1
}

fn shrink(mut bad: (u32, u32)) -> (u32, u32) {
    loop {
        let (a, b) = bad;
        let smaller = [(a / 2, b), (a, b / 2), (a.saturating_sub(1), b), (a, b.saturating_sub(1))];
        match smaller.into_iter().find(|&c| c != bad && !holds(c)) {
            Some(next) => bad = next,
            None => return bad,
        }
    }
}

fn main() {
    let mut seed = 9u64;
    let mut random = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) % 500) as u32 + 1
    };
    let found = std::iter::repeat_with(|| (random(), random())).take(200).find(|&c| !holds(c));
    match found {
        Some(big) => {
            let small = shrink(big);
            println!("fails for {big:?}");
            println!("smallest found {small:?}, product {}", small.0 * small.1);
        }
        None => println!("no failure found"),
    }
}

#[test]
fn a_shrunk_input_still_fails() {
    let small = shrink((400, 400));
    assert!(!holds(small));
    assert!(holds((small.0 - 1, small.1)));
}
