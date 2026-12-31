mod billing {
    /// Proof that somebody compared a job with a balance. The field is private.
    pub struct Admitted {
        pages: u8,
    }

    pub fn admit(available: u8, pages: u8) -> Option<Admitted> {
        (pages <= available).then_some(Admitted { pages })
    }

    pub fn debit(available: u8, job: Admitted) -> u8 {
        available - job.pages
    }
}

fn main() {
    let job = billing::admit(10, 8).expect("8 pages fit in 10");
    println!("admitted against a balance of 10");
    println!("balance after: {}", billing::debit(3, job));
}
