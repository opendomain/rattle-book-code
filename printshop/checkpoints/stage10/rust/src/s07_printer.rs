//! Stage 7: a device that can refuse or fail to answer.
use crate::s04_ledger::Ledger;
use std::io::Write;

// == Simulated device and failures ==
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    Done,
    Refused,
    TimedOut,
}
pub trait Printer {
    fn print(&mut self, pages: u8) -> Reply;
}
pub struct Fake {
    pub reply: Reply,
}
impl Printer for Fake {
    fn print(&mut self, _pages: u8) -> Reply {
        self.reply
    }
}

// == Unknown outcomes ==
/// How many pages to keep holding after a reply.
pub fn still_held(reply: Reply, held: u8) -> u8 {
    match reply {
        Reply::Done | Reply::Refused => 0,
        Reply::TimedOut => held,
    }
}

/// Charge on success, give back on refusal, keep holding when unknown.
pub fn print_reserved(p: &mut impl Printer, ledger: &mut Ledger, pages: u8) -> Reply {
    let reply = p.print(pages);
    match reply {
        Reply::Done => ledger.settle(pages),
        Reply::Refused => ledger.release(pages),
        Reply::TimedOut => {}
    }
    reply
}

// == IO contracts ==
pub fn report(out: &mut impl Write, ledger: &Ledger) -> std::io::Result<()> {
    writeln!(
        out,
        "available {} reserved {}",
        ledger.available(),
        ledger.reserved()
    )
}

pub fn announce() {
    println!("printing");
}
pub fn quiet() {}

pub fn run() {
    let mut printer = Fake {
        reply: Reply::TimedOut,
    };
    let mut ledger = Ledger::new(10);
    if ledger.reserve(4).is_ok() {
        let reply = print_reserved(&mut printer, &mut ledger, 4);
        let _held = still_held(reply, 4);
    }
    announce();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_replies() {
        for (reply, expect) in [
            (Reply::Done, (6, 0)),
            (Reply::Refused, (10, 0)),
            (Reply::TimedOut, (6, 4)),
        ] {
            let mut ledger = Ledger::new(10);
            ledger.reserve(4).unwrap();
            print_reserved(&mut Fake { reply }, &mut ledger, 4);
            assert_eq!(ledger.model(), expect);
        }
    }
}
