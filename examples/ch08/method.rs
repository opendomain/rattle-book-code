struct Shop {
    jobs: Vec<u8>,
    printed: u32,
}

impl Shop {
    fn record(&mut self, pages: u8) {
        self.printed += u32::from(pages);
    }

    // Rejected: `record` needs all of `self` while `self.jobs` is on loan.
    //
    // fn run(&mut self) {
    //     for &pages in &self.jobs { self.record(pages); }
    // }

    fn run_take(&mut self) {
        for pages in std::mem::take(&mut self.jobs) {
            self.record(pages);
        }
    }

    fn run_fields(&mut self) {
        for &pages in &self.jobs {
            add(&mut self.printed, pages);     // borrow only the field needed
        }
    }
}

fn add(total: &mut u32, pages: u8) {
    *total += u32::from(pages);
}

fn main() {
    let mut a = Shop { jobs: vec![3, 4], printed: 0 };
    a.run_fields();
    println!("fields: printed {}, still queued {:?}", a.printed, a.jobs);
    let mut b = Shop { jobs: vec![3, 4], printed: 0 };
    b.run_take();
    println!("take:   printed {}, still queued {:?}", b.printed, b.jobs);
}
