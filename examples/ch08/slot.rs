#[derive(Debug)]
#[allow(dead_code)] // the field is only ever printed
struct Ticket { pages: u8 }

struct Printer {
    current: Option<Ticket>,
}

impl Printer {
    /// Hands the ticket back if the printer is busy.
    fn load(&mut self, t: Ticket) -> Result<(), Ticket> {
        if self.current.is_some() {
            return Err(t);
        }
        self.current = Some(t);
        Ok(())
    }
    fn unload(&mut self) -> Option<Ticket> {
        self.current.take()
    }
    fn swap(&mut self, t: Ticket) -> Option<Ticket> {
        self.current.replace(t)
    }
}

fn main() {
    let mut p = Printer { current: None };
    println!("{:?}", p.load(Ticket { pages: 3 }));
    println!("{:?}", p.load(Ticket { pages: 9 }));
    println!("swapped out: {:?}", p.swap(Ticket { pages: 5 }));
    println!("unload: {:?}, again: {:?}", p.unload(), p.unload());
}
