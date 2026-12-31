// Which wrong ways of serving a queue does each clause catch?
type Serve = fn(&[u32]) -> Vec<u32>;
type Clause = fn(&[u32], &[u32]) -> bool; // old queue, new queue

fn serve_first(queue: &[u32]) -> Vec<u32> {
    queue[1..].to_vec() // remove the first job
}

fn mischief(queue: &[u32]) -> Vec<u32> {
    let mut rest = serve_first(queue); // remove it, and reorder the rest
    rest.sort();
    rest
}

fn forgetful(queue: &[u32]) -> Vec<u32> {
    let mut rest = Vec::new(); // remove it, and drop duplicates
    for &job in &queue[1..] {
        if !rest.contains(&job) {
            rest.push(job);
        }
    }
    rest
}

fn sorted(jobs: &[u32]) -> Vec<u32> {
    let mut jobs = jobs.to_vec();
    jobs.sort();
    jobs
}

/// Every order of the jobs 1 to 4, plus two queues with repeats.
fn queues() -> Vec<Vec<u32>> {
    let mut all = Vec::new();
    for a in 1..=4 {
        for b in 1..=4 {
            for c in 1..=4 {
                for d in 1..=4 {
                    let queue = vec![a, b, c, d];
                    if sorted(&queue) == [1, 2, 3, 4] {
                        all.push(queue);
                    }
                }
            }
        }
    }
    all.push(vec![1, 2, 2]);
    all.push(vec![2, 3, 1, 1]);
    all
}

fn main() {
    let clauses: [(&str, Clause); 4] = [
        ("one shorter", |old, new| new.len() == old.len() - 1),
        ("only old jobs", |old, new| new.iter().all(|j| old[1..].contains(j))),
        ("same jobs", |old, new| sorted(new) == sorted(&old[1..])),
        ("same order", |old, new| new == &old[1..]),
    ];
    let bodies: [(&str, Serve); 3] =
        [("serve_first", serve_first), ("mischief", mischief), ("forgetful", forgetful)];
    let queues = queues();
    print!("{:14}", "");
    for (name, _) in bodies {
        print!("{name:>13}");
    }
    println!();
    for (name, clause) in clauses {
        print!("{name:14}");
        for (_, body) in bodies {
            let passes = queues.iter().all(|q| clause(q, &body(q)));
            print!("{:>13}", if passes { "passes" } else { "caught" });
        }
        println!();
    }
}
