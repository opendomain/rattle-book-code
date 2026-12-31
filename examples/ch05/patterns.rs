// The parts of pattern syntax that `match` examples usually leave out.
enum Request {
    Print { pages: u32, copies: u32 },
    Cancel(u64),
    Status,
}

fn describe(request: &Request) -> String {
    match request {
        Request::Print { pages: 0, .. } | Request::Print { copies: 0, .. } => "nothing".into(),
        Request::Print { pages: n @ 1..=10, copies: 1 } => format!("small, {n} pages"),
        Request::Print { pages, copies } if pages.checked_mul(*copies).is_none() => {
            "too large to count".into() // the part after `if` is a match guard
        }
        Request::Print { pages, copies } => format!("{} pages in all", pages * copies),
        Request::Cancel(id) => format!("cancel {id}"),
        Request::Status => "status".into(),
    }
}

fn job_number(line: &str) -> Option<u64> {
    let Some(("cancel", id)) = line.split_once(' ') else {
        return None; // `let ... else` must leave the function here
    };
    id.parse().ok()
}

fn main() {
    let requests = [
        Request::Print { pages: 0, copies: 3 },
        Request::Print { pages: 4, copies: 1 },
        Request::Print { pages: 4_000_000_000, copies: 2 },
        Request::Print { pages: 20, copies: 2 },
        Request::Cancel(7),
        Request::Status,
    ];
    for request in &requests {
        println!("{}", describe(request));
    }
    if let Some(id) = job_number("cancel 12") {
        println!("parsed {id}");
    }
    println!("{:?} {:?}", job_number("cancel x"), job_number("print 3"));
}
