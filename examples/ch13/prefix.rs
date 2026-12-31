// How many jobs, taken from the front of the queue, can this balance pay for?
fn affordable(queue: &[u32], balance: u32) -> usize {
    let mut spent = 0; // invariant: spent is the total of queue[..count], and spent <= balance
    let mut count = 0;
    while count < queue.len() && queue[count] <= balance - spent {
        spent += queue[count];
        count += 1;
    }
    count
}

/// The plain meaning, too slow to ship and easy to believe.
fn expected(queue: &[u32], balance: u32) -> usize {
    let fits = |n: &usize| queue[..*n].iter().map(|&p| u64::from(p)).sum::<u64>() <= u64::from(balance);
    (0..=queue.len()).rev().find(fits).unwrap_or(0)
}

/// Every queue of up to `length` jobs drawn from `sizes`.
fn queues(length: usize, sizes: &[u32]) -> Vec<Vec<u32>> {
    let mut all = vec![vec![]];
    let mut last = vec![vec![]];
    for _ in 0..length {
        last = last
            .iter()
            .flat_map(|q: &Vec<u32>| sizes.iter().map(move |&s| [q.as_slice(), &[s]].concat()))
            .collect();
        all.extend(last.clone());
    }
    all
}

fn main() {
    println!("[3, 4, 2] with 7 pages: {} jobs", affordable(&[3, 4, 2], 7));
    println!("[1, huge] with huge - 1: {} jobs", affordable(&[1, u32::MAX], u32::MAX - 1));
    let mut cases = 0;
    for queue in queues(5, &[0, 1, 2, 5]) {
        for balance in 0..=12 {
            assert_eq!(affordable(&queue, balance), expected(&queue, balance), "{queue:?} {balance}");
            cases += 1;
        }
    }
    println!("agrees with the plain meaning in {cases} cases");
}
