mod billing {
    pub struct Admitted {
        pages: u8,
    }
}

fn main() {
    let job = billing::Admitted { pages: 200 };
}
