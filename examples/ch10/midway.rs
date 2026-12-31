struct Ledger { available: u8, reserved: u8 }       // rule: the sum fits in a byte

impl Ledger {
    fn sum(&self) -> u16 {
        u16::from(self.available) + u16::from(self.reserved)
    }
    fn release(&mut self, pages: u8) {
        println!("  before           sum {}", self.sum());
        self.available += pages;                     // credit first
        println!("  half way         sum {}", self.sum());
        self.reserved -= pages;                      // then drop the hold
        println!("  after            sum {}", self.sum());
    }
}

fn main() {
    let mut l = Ledger { available: 200, reserved: 55 };
    l.release(55);
}
