#[derive(Debug)]
struct Job { owner: u32, pages: u8 }

#[derive(Debug)]
enum State {
    Queued,
    Printing { done: u8 },
    Failed(String),
}

fn remaining(job: &Job, state: &State) -> Option<u8> {
    match state {
        State::Queued => Some(job.pages),
        State::Printing { done } if *done <= job.pages => Some(job.pages - done),
        State::Printing { .. } => None,
        State::Failed(_) => None,
    }
}

fn owner_of(line: &str) -> u32 {
    let Some((head, _)) = line.split_once(':') else {
        return 0;
    };
    head.trim().parse().unwrap_or(0)
}

fn main() {
    let job = Job { owner: 7, pages: 12 };
    let states = [
        State::Queued,
        State::Printing { done: 5 },
        State::Printing { done: 13 },
        State::Failed(String::from("paper jam")),
    ];
    for state in &states {
        println!("{state:?} -> {:?}", remaining(&job, state));
    }
    if let State::Failed(reason) = &states[3] {
        println!("customer {} must be told: {reason}", job.owner);
    }
    println!("owner of '7: report': {}", owner_of("7: report"));
    println!("owner of 'report':    {}", owner_of("report"));
    let Job { owner, pages } = job;
    println!("taken apart: {owner}, {pages}");
}
