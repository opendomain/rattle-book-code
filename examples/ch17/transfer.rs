// Moving pages between two accounts. Each account has its own lock.
use std::sync::Mutex;
use std::thread;

struct Account {
    id: u32,
    pages: Mutex<u32>,
}

fn transfer(from: &Account, to: &Account, pages: u32) -> bool {
    if from.id == to.id {
        return false; // locking one mutex twice would never return
    }
    // Always lock the smaller id first, whichever way the pages are going.
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut first_pages = first.pages.lock().unwrap();
    let mut second_pages = second.pages.lock().unwrap();
    let (source, target) = if first.id == from.id {
        (&mut *first_pages, &mut *second_pages)
    } else {
        (&mut *second_pages, &mut *first_pages)
    };
    match (source.checked_sub(pages), target.checked_add(pages)) {
        (Some(left), Some(more)) => {
            *source = left;
            *target = more;
            true
        }
        _ => false,
    }
}

fn main() {
    let ada = Account { id: 1, pages: Mutex::new(500) };
    let bo = Account { id: 2, pages: Mutex::new(500) };
    thread::scope(|s| {
        s.spawn(|| (0..10_000).for_each(|_| { transfer(&ada, &bo, 3); }));
        s.spawn(|| (0..10_000).for_each(|_| { transfer(&bo, &ada, 3); }));
    });
    let total = *ada.pages.lock().unwrap() + *bo.pages.lock().unwrap();
    println!("after 20000 transfers in both directions, total pages: {total}");
    println!("to itself: {}", transfer(&ada, &ada, 1));
}
