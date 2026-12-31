use std::convert::TryFrom;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Pages(u8);

#[derive(Debug)]
#[allow(dead_code)] // read only through Debug
struct OutOfRange(u32);

impl TryFrom<u32> for Pages {
    type Error = OutOfRange;
    fn try_from(n: u32) -> Result<Self, OutOfRange> {
        match n {
            1..=100 => Ok(Pages(n as u8)),        // safe: the arm limits n
            _ => Err(OutOfRange(n)),
        }
    }
}

impl From<Pages> for u32 {
    fn from(p: Pages) -> u32 { u32::from(p.0) }
}

fn cost(pages: Pages) -> u32 { u32::from(pages) * 5 }

fn main() {
    for n in [0, 1, 100, 101, 356] {
        match Pages::try_from(n) {
            Ok(p) => println!("{n:>3}: {p:?} costs {}", cost(p)),
            Err(e) => println!("{n:>3}: rejected, {e:?}"),
        }
    }
    println!("356 as u8 would be {}", 356_u32 as u8);
}
