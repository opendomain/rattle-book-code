// Waiting longer each time, not in step with other clients, and giving up.
struct Bucket { tokens: u32, capacity: u32 }

impl Bucket {
    fn take(&mut self) -> bool {
        if self.tokens == 0 { return false; }
        self.tokens -= 1;
        true
    }
    fn refill(&mut self, n: u32) {
        self.tokens = self.tokens.saturating_add(n).min(self.capacity);
    }
}

/// The wait before retry `attempt`, between half of the doubled base and all of it.
fn backoff_ms(attempt: u32, random: u64) -> u64 {
    let full = 100u64.saturating_mul(1 << attempt.min(6));
    full / 2 + random % (full / 2 + 1)
}

fn main() {
    let mut budget = Bucket { tokens: 2, capacity: 2 };
    for attempt in 0..4 {
        if !budget.take() {
            println!("attempt {attempt}: retry budget spent, report the failure");
            break;
        }
        println!("attempt {attempt}: wait {} ms", backoff_ms(attempt, 7));
    }
    budget.refill(1); // a later success earns some of the budget back
    println!("tokens after one success: {}", budget.tokens);
}

#[test]
fn waits_stay_in_range_and_the_bucket_never_overfills() {
    for attempt in 0..100 {
        for random in [0, 1, u64::MAX] {
            assert!((50..=6400).contains(&backoff_ms(attempt, random)));
        }
    }
    let mut b = Bucket { tokens: 0, capacity: 3 };
    assert!(!b.take());
    b.refill(u32::MAX);
    assert_eq!(b.tokens, 3);
}
