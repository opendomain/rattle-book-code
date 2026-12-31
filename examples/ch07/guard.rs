use std::io::Write;

struct Reservation;

impl Drop for Reservation {
    fn drop(&mut self) {
        println!("  releasing the reservation");
    }
}

fn print_job() {
    let _held = Reservation;
    println!("  printing");
    std::io::stdout().flush().ok();
    panic!("printer on fire");
}

fn main() {
    let outcome = std::panic::catch_unwind(print_job);
    println!("  caught: {}", outcome.is_err());
    println!("  next job");
}
