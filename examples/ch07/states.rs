struct Held { pages: u8 }
struct Printed { pages: u8 }

#[allow(dead_code)] // the number is read through Debug
#[derive(Debug)]
enum Outcome {
    Charged(u8),
    Refunded(u8),
}

impl Held {
    fn print(self, printer_works: bool) -> Result<Printed, Held> {
        if printer_works { Ok(Printed { pages: self.pages }) } else { Err(self) }
    }
    fn refund(self) -> Outcome { Outcome::Refunded(self.pages) }
}

impl Printed {
    fn settle(self) -> Outcome { Outcome::Charged(self.pages) }
}

fn serve(job: Held, printer_works: bool) -> Outcome {
    match job.print(printer_works) {
        Ok(done) => done.settle(),
        Err(still_held) => still_held.refund(),
    }
}

fn main() {
    println!("{:?}", serve(Held { pages: 12 }, true));
    println!("{:?}", serve(Held { pages: 12 }, false));
}
