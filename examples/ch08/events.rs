enum Event {
    Printed { customer: u32, pages: u8 },
    Jammed { customer: u32 },
}

struct Billing { charged: u32 }
struct Audit { lines: Vec<String> }

impl Billing {
    fn on(&mut self, e: &Event) {
        if let Event::Printed { pages, .. } = e {
            self.charged += u32::from(*pages);
        }
    }
}

impl Audit {
    fn on(&mut self, e: &Event) {
        self.lines.push(match e {
            Event::Printed { customer, pages } => format!("{customer}: printed {pages}"),
            Event::Jammed { customer } => format!("{customer}: jam"),
        });
    }
}

fn main() {
    let mut billing = Billing { charged: 0 };
    let mut audit = Audit { lines: Vec::new() };
    let events = [Event::Printed { customer: 7, pages: 12 }, Event::Jammed { customer: 9 }];
    for e in &events {
        billing.on(e);                 // each listener borrows the event
        audit.on(e);
    }
    println!("charged {}", billing.charged);
    println!("{:?}", audit.lines);
}
