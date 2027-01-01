//! The finished shop as a command-line program. It reads one command per line and answers
//! each with the ledger that results, so two implementations can be compared line by line.
//!
//! Exit status 0 means every line was understood; 2 means a line was not, and nothing after
//! it was run.
use printshop::s04_ledger::{Held, Ledger, Stage, cancel};
use printshop::s06_requests::{Outcome, RequestId, Shop};
use printshop::s07_printer::{Fake, Reply, print_reserved};
use std::io::BufRead;
use std::process::ExitCode;

fn state(ledger: &Ledger) -> String {
    format!(
        "available={} reserved={}",
        ledger.available(),
        ledger.reserved()
    )
}

/// Runs one command, or returns `None` if it is not one.
fn answer(shop: &mut Shop, words: &[&str]) -> Option<String> {
    Some(match *words {
        // A client asks for pages. Sending the same id again is safe.
        ["submit", id, pages] => {
            let outcome = shop.submit(RequestId(id.parse().ok()?), pages.parse().ok()?);
            match outcome {
                Outcome::Accepted => "accepted".into(),
                Outcome::Refused => "refused".into(),
                Outcome::Conflict => "conflict".into(),
            }
        }
        // Send a held job to a printer that will answer as told.
        ["print", id, reply] => {
            let reply = match reply {
                "done" => Reply::Done,
                "refused" => Reply::Refused,
                "timeout" => Reply::TimedOut,
                _ => return None,
            };
            match print_reserved(&mut Fake { reply }, &mut shop.ledger, id.parse().ok()?) {
                Some(Reply::Done) => "printed".into(),
                Some(Reply::Refused) => "printer-refused".into(),
                Some(Reply::TimedOut) => "no-reply".into(),
                None => "not-sent".into(),
            }
        }
        ["cancel", id] => {
            let id = id.parse().ok()?;
            let cancelled = match shop.ledger.held_pages(id) {
                Some(pages) => {
                    let mut job = Held {
                        id,
                        pages,
                        cancelled: false,
                    };
                    cancel(&mut shop.ledger, &mut job)
                }
                None => false,
            };
            if cancelled {
                "cancelled".into()
            } else {
                "not-cancelled".into()
            }
        }
        ["status", id] => {
            let id = id.parse().ok()?;
            match shop.ledger.status(id) {
                Some(Stage::Pending) => format!("pending {}", shop.ledger.held_pages(id)?),
                Some(Stage::Unknown) => format!("outcome-unknown {}", shop.ledger.held_pages(id)?),
                Some(Stage::Settled) => "settled".into(),
                Some(Stage::Released) => "released".into(),
                Some(Stage::Cancelled) => "cancelled".into(),
                None => "unknown".into(),
            }
        }
        // Someone has looked in the output tray and now knows what happened.
        ["reconcile", id, finding] => {
            let id = id.parse().ok()?;
            let (done, word) = match finding {
                "printed" => (
                    shop.ledger.is_unknown(id) && shop.ledger.settle_job(id),
                    "settled",
                ),
                "not-printed" => (
                    shop.ledger.is_unknown(id) && shop.ledger.release_job(id),
                    "released",
                ),
                _ => return None,
            };
            if done {
                word.into()
            } else {
                "unchanged".into()
            }
        }
        _ => return None,
    })
}

fn main() -> ExitCode {
    let mut shop: Option<Shop> = None;
    for (number, line) in std::io::stdin().lock().lines().enumerate() {
        let Ok(line) = line else {
            return ExitCode::from(2);
        };
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        if words.first().is_none_or(|word| word.starts_with('#')) {
            continue;
        }
        // The first command opens the shop with its credit.
        let reply = match (&mut shop, words.as_slice()) {
            (None, ["open", credit]) => credit.parse().ok().map(|credit| {
                shop = Some(Shop::new(credit));
                "opened".to_string()
            }),
            (Some(open), words) => answer(open, words),
            (None, _) => None,
        };
        match (reply, &shop) {
            (Some(reply), Some(shop)) => println!("{reply} {}", state(&shop.ledger)),
            _ => {
                println!("bad line {}", number + 1);
                return ExitCode::from(2);
            }
        }
    }
    if let Some(shop) = &shop {
        println!(
            "final {} pending={}",
            state(&shop.ledger),
            shop.ledger.pending_pages()
        );
    } else {
        println!("missing open");
        return ExitCode::from(2);
    }
    ExitCode::SUCCESS
}
