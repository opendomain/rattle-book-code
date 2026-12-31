mod size {
    #[derive(Debug, Clone, Copy)]
    pub struct JobSize(u8);                       // always 1..=100

    #[derive(Debug)]
    pub enum BadSize { Empty, TooLarge }

    impl JobSize {
        pub fn new(pages: u32) -> Result<JobSize, BadSize> {
            match pages {
                0 => Err(BadSize::Empty),
                1..=100 => Ok(JobSize(pages as u8)),
                _ => Err(BadSize::TooLarge),
            }
        }
        pub fn pages(self) -> u8 { self.0 }
    }
}

fn admit(balance: u8, job: size::JobSize) -> Option<u8> {
    balance.checked_sub(job.pages())
}

fn main() {
    for requested in [0, 30, 60, 101] {
        match size::JobSize::new(requested) {
            Ok(job) => println!("{requested:>3}: {:?}", admit(40, job)),
            Err(why) => println!("{requested:>3}: {why:?}"),
        }
    }
}
