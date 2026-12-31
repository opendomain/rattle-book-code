struct Reservation(u8);

impl Drop for Reservation {
    fn drop(&mut self) { println!("released {} pages", self.0); }
}

fn main() {
    {
        let _a = Reservation(1);
    }
    {
        let b = Reservation(2);
        std::mem::forget(b);                // safe Rust, and no release
    }
    {
        let c = Box::new(Reservation(3));
        Box::leak(c);                       // parked forever
    }
    println!("done");
}
