// Box, Rc, RefCell and Weak: when one plain owner is not enough.
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

/// A list that contains itself needs a `Box`, which has a known size.
enum Chain {
    Job(u32, Box<Chain>),
    End,
}

fn total(chain: &Chain) -> u32 {
    match chain {
        Chain::Job(pages, rest) => pages + total(rest), // `&Box<Chain>` acts as `&Chain`
        Chain::End => 0,
    }
}

/// A smart pointer of our own: `Deref` lets it be used like what it holds.
struct Audited(String);

impl Deref for Audited {
    type Target = String;
    fn deref(&self) -> &String {
        &self.0
    }
}

struct Printer {
    log: RefCell<Vec<String>>, // may be changed through `&Printer`
}

struct Job {
    printer: Weak<Printer>, // does not keep the printer alive
}

fn main() {
    let chain = Chain::Job(3, Box::new(Chain::Job(4, Box::new(Chain::End))));
    println!("total {}", total(&chain));
    println!("length {}", Audited("ada".into()).len());

    let printer = Rc::new(Printer { log: RefCell::new(Vec::new()) });
    let front_desk = Rc::clone(&printer); // a second owner, not a second printer
    let job = Job { printer: Rc::downgrade(&printer) };
    front_desk.log.borrow_mut().push("queued".into());
    println!("owners {}, log {:?}", Rc::strong_count(&printer), printer.log.borrow());

    let reading = printer.log.borrow();
    println!("second writer refused: {}", printer.log.try_borrow_mut().is_err());
    drop(reading);

    println!("printer there: {}", job.printer.upgrade().is_some());
    drop(printer);
    drop(front_desk);
    println!("printer there: {}", job.printer.upgrade().is_some());
}
