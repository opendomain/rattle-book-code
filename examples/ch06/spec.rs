// The admission rules as four clauses: when each applies, and what the result must then be.
pub const MAX_JOB: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reply {
    Empty,
    TooLarge,
    NoCredit,
    Left(i64), // accepted: what remains
}

pub fn accepted(reply: Reply) -> bool {
    matches!(reply, Reply::Left(_))
}

pub fn admit(balance: i64, pages: i64) -> Reply {
    if pages == 0 {
        return Reply::Empty;
    }
    if pages > MAX_JOB {
        return Reply::TooLarge;
    }
    if pages > balance {
        return Reply::NoCredit;
    }
    Reply::Left(balance - pages)
}

pub type Function = fn(i64, i64) -> Reply;

pub struct Clause {
    pub name: &'static str,
    pub applies: fn(i64, i64) -> bool,        // balance, pages
    pub holds: fn(i64, i64, Reply) -> bool,   // balance, pages, result
}

pub const CLAUSES: [Clause; 4] = [
    Clause {
        name: "accepted",
        applies: |b, p| 0 < p && p <= MAX_JOB && p <= b,
        holds: |b, p, r| r == Reply::Left(b - p),
    },
    Clause { name: "empty", applies: |_, p| p == 0, holds: |_, _, r| r == Reply::Empty },
    Clause { name: "large", applies: |_, p| p > MAX_JOB, holds: |_, _, r| r == Reply::TooLarge },
    Clause {
        name: "short",
        applies: |b, p| 0 < p && p <= MAX_JOB && b < p,
        holds: |_, _, r| r == Reply::NoCredit,
    },
];

pub fn broken_clauses(function: Function, clauses: &[Clause]) -> Vec<&'static str> {
    clauses
        .iter()
        .filter(|c| {
            (0..256).any(|b| {
                (0..256).any(|p| (c.applies)(b, p) && !(c.holds)(b, p, function(b, p)))
            })
        })
        .map(|c| c.name)
        .collect()
}
