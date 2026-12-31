// A report asks for the queue's total after every job. Count the additions.
struct Recount {
    pages: Vec<u32>,
}
impl Recount {
    fn push_and_total(&mut self, page: u32, additions: &mut u64) -> u64 {
        self.pages.push(page);
        self.pages.iter().inspect(|_| *additions += 1).map(|&p| u64::from(p)).sum()
    }
}

struct Running {
    pages: Vec<u32>,
    total: u64, // invariant: the sum of `pages`
}
impl Running {
    fn push_and_total(&mut self, page: u32, additions: &mut u64) -> u64 {
        self.pages.push(page);
        self.total += u64::from(page);
        *additions += 1;
        self.total
    }
}

fn main() {
    for jobs in [10, 100, 1000] {
        let (mut slow, mut fast) = (Recount { pages: vec![] }, Running { pages: vec![], total: 0 });
        let (mut a, mut b) = (0, 0);
        for job in 0..jobs {
            assert_eq!(slow.push_and_total(job % 7, &mut a), fast.push_and_total(job % 7, &mut b));
        }
        println!("{jobs:5} jobs: recount {a:7} additions, running total {b:5}");
    }
}
