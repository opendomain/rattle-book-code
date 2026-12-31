struct Hold<'a> {
    reserved: &'a mut u8,
    pages: u8,
    committed: bool,
}

impl<'a> Hold<'a> {
    fn new(reserved: &'a mut u8, pages: u8) -> Self {
        *reserved += pages;
        Hold { reserved, pages, committed: false }
    }
    fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        if !self.committed {
            *self.reserved -= self.pages;
        }
    }
}

fn attempt(reserved: &mut u8, printer_works: bool) -> Result<(), &'static str> {
    let hold = Hold::new(reserved, 12);
    if !printer_works {
        return Err("jam");               // `hold` is dropped: undone
    }
    hold.commit();                       // kept
    Ok(())
}

fn main() {
    let mut reserved = 0;
    println!("{:?} -> reserved {reserved}", attempt(&mut reserved, false));
    println!("{:?} -> reserved {reserved}", attempt(&mut reserved, true));
}
