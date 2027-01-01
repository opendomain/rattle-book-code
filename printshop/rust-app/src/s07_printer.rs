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
    fn print(&mut self, id: u64, pages: u8) -> Reply;
}
pub struct Fake {
    pub reply: Reply,
}
impl Printer for Fake {
    fn print(&mut self, _id: u64, _pages: u8) -> Reply {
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

/// Send a held job to the printer: charge on success, give back on refusal,
/// keep holding when unknown. A job that is not pending is never sent.
pub fn print_reserved(p: &mut impl Printer, ledger: &mut Ledger, id: u64) -> Option<Reply> {
    let pages = ledger.held_pages(id)?;
    if !ledger.begin_print(id) {
        return None;
    }
    let reply = p.print(id, pages);
    match reply {
        Reply::Done => {
            ledger.settle_job(id);
        }
        Reply::Refused => {
            ledger.release_job(id);
        }
        Reply::TimedOut => {}
    }
    Some(reply)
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
    if ledger.hold(1, 4)
        && let Some(reply) = print_reserved(&mut printer, &mut ledger, 1)
    {
        let _held = still_held(reply, 4);
    }
    announce();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_job_is_not_printed_again() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4));
        let mut printer = Fake { reply: Reply::Done };
        assert_eq!(
            print_reserved(&mut printer, &mut ledger, 1),
            Some(Reply::Done)
        );
        assert_eq!(print_reserved(&mut printer, &mut ledger, 1), None);
        assert_eq!(ledger.model(), (6, 0));
    }

    #[test]
    fn a_timeout_is_settled_later_by_id() {
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4) && ledger.hold(2, 3));
        print_reserved(
            &mut Fake {
                reply: Reply::TimedOut,
            },
            &mut ledger,
            1,
        );
        assert_eq!(ledger.model(), (3, 7));
        assert!(ledger.release_job(1));
        assert!(!ledger.settle_job(1));
        assert_eq!(ledger.model(), (7, 3));
    }

    #[test]
    fn lost_reply_does_not_send_or_refund_twice() {
        struct Counted(u8);
        impl Printer for Counted {
            fn print(&mut self, id: u64, pages: u8) -> Reply {
                assert_eq!((id, pages), (1, 4));
                self.0 += 1; // physical output occurred; reply was lost
                Reply::TimedOut
            }
        }
        let mut ledger = Ledger::new(10);
        assert!(ledger.hold(1, 4));
        let mut printer = Counted(0);
        assert_eq!(
            print_reserved(&mut printer, &mut ledger, 1),
            Some(Reply::TimedOut)
        );
        assert!(ledger.is_unknown(1));
        assert_eq!(print_reserved(&mut printer, &mut ledger, 1), None);
        let mut job = crate::s04_ledger::Held {
            id: 1,
            pages: 4,
            cancelled: false,
        };
        assert!(!crate::s04_ledger::cancel(&mut ledger, &mut job));
        assert_eq!(printer.0, 1);
        assert_eq!(ledger.model(), (6, 4));
        assert!(ledger.settle_job(1)); // authoritative result
        assert!(!ledger.release_job(1));
        assert_eq!(ledger.model(), (6, 0));
    }

    #[test]
    fn three_replies() {
        for (reply, expect) in [
            (Reply::Done, (6, 0)),
            (Reply::Refused, (10, 0)),
            (Reply::TimedOut, (6, 4)),
        ] {
            let mut ledger = Ledger::new(10);
            assert!(ledger.hold(1, 4));
            print_reserved(&mut Fake { reply }, &mut ledger, 1);
            assert_eq!(ledger.model(), expect);
        }
    }
}
