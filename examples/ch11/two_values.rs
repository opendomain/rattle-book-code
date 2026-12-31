#[derive(Clone)]
struct Held { pages: u8, cancelled: bool }

fn cancel(job: &mut Held, balance: &mut u8) -> bool {
    if job.cancelled { return false; }
    job.cancelled = true;
    *balance += job.pages;
    true
}

fn main() {
    let mut balance = 0u8;
    let mut job = Held { pages: 4, cancelled: false };
    let mut copy = job.clone();                       // a second value for one job
    println!("first:  {}", cancel(&mut job, &mut balance));
    println!("again:  {}", cancel(&mut job, &mut balance));
    println!("copy:   {}", cancel(&mut copy, &mut balance));
    println!("balance {balance} for a job of 4 pages");
}
