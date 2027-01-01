// Undo a step only if a later one fails.
struct Reservation<'a> { pages: &'a mut u32, held: u32, keep: bool }

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if !self.keep { *self.pages += self.held; }
    }
}

fn print_job(pages: &mut u32, wanted: u32, printer_ok: bool) -> Result<(), &'static str> {
    if wanted > *pages { return Err("not enough pages"); }
    *pages -= wanted;
    let mut hold = Reservation { pages, held: wanted, keep: false };
    if !printer_ok { return Err("printer failed"); } // the guard gives the pages back
    hold.keep = true;
    Ok(())
}

fn main() {
    let mut pages = 10;
    println!("{:?}, {pages} left", print_job(&mut pages, 4, false));
    println!("{:?}, {pages} left", print_job(&mut pages, 4, true));
}

#[test]
fn a_failure_leaves_the_balance_alone() {
    let mut pages = 10;
    assert!(print_job(&mut pages, 4, false).is_err());
    assert_eq!(pages, 10);
}
