// Three jobs of 8 pages arrive before the first is printed. The customer has 10.
fn balance_only(mut balance: i32, jobs: &[i32]) -> (usize, i32) {
    // Nothing moves until printing.
    let accepted: Vec<i32> = jobs.iter().copied().filter(|&j| j <= balance).collect();
    for j in &accepted {
        balance -= j;
    }
    (accepted.len(), balance)
}

fn with_reserve(balance: i32, jobs: &[i32]) -> (usize, i32) {
    let (mut available, mut reserved, mut accepted) = (balance, 0, 0);
    for &j in jobs {
        if j <= available {
            available -= j;
            reserved += j;
            accepted += 1;
        }
    }
    let _ = reserved; // held until the printer reports
    (accepted, available)
}

fn main() {
    let policies: [(&str, fn(i32, &[i32]) -> (usize, i32)); 2] =
        [("balance only", balance_only), ("with reserve", with_reserve)];
    for (name, policy) in policies {
        let (accepted, left) = policy(10, &[8, 8, 8]);
        println!("{name:13} accepted {accepted} jobs, balance afterwards {left}");
    }
}
