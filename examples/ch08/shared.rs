use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let ledger = Rc::new(RefCell::new(vec![20u8]));
    let billing = Rc::clone(&ledger);
    let audit = Rc::clone(&ledger);
    println!("owners: {}", Rc::strong_count(&ledger));

    billing.borrow_mut()[0] -= 12;
    println!("audit sees {:?}", audit.borrow());

    let reading = audit.borrow();
    let attempt = billing.try_borrow_mut();
    println!("write while reading: {}", if attempt.is_ok() { "allowed" } else { "refused" });
    drop(attempt);
    drop(reading);
    println!("after reader is gone: {}", billing.try_borrow_mut().is_ok());
}
