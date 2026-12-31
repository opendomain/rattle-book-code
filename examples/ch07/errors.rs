use std::num::ParseIntError;

#[allow(dead_code)]
#[derive(Debug)]
enum Failure {
    BadRequest(ParseIntError),
    NoCredit { had: u8, needed: u8 },
}

impl From<ParseIntError> for Failure {
    fn from(e: ParseIntError) -> Self { Failure::BadRequest(e) }
}

fn charge(balance: u8, request: &str) -> Result<u8, Failure> {
    let pages: u8 = request.trim().parse()?;       // converted by `From`
    balance
        .checked_sub(pages)
        .ok_or(Failure::NoCredit { had: balance, needed: pages })
}

fn main() {
    for request in ["12", " 30 ", "lots", "300"] {
        match charge(20, request) {
            Ok(left) => println!("{request:?}: ok, {left} left"),
            Err(why) => println!("{request:?}: {why:?}"),
        }
    }
    let all: Result<Vec<u8>, Failure> = ["3", "4", "50"].iter().map(|r| charge(20, r)).collect();
    println!("all or nothing: {all:?}");
}
