// Methods, associated functions and the other shapes a struct can take.
#[derive(Debug, Clone)]
struct Job {
    owner: String,
    pages: u32,
    color: bool,
}

struct JobId(u64); // a tuple struct: a number that cannot be mistaken for a page count

struct Black; // a unit struct: a type with no data

impl Job {
    fn new(owner: &str, pages: u32) -> Self {
        // associated function: no `self`, called as `Job::new`
        Self { owner: owner.to_string(), pages, color: false }
    }

    fn price(&self) -> u32 {
        self.pages * if self.color { 50 } else { 10 }
    }

    fn add_pages(&mut self, extra: u32) {
        self.pages = self.pages.saturating_add(extra);
    }

    fn into_owner(self) -> String {
        self.owner // takes the job apart; the caller can no longer use it
    }
}

impl Black {
    fn name(&self) -> &str {
        "black"
    }
}

fn main() {
    let mut job = Job::new("Ada", 3);
    job.add_pages(2);
    let id = JobId(41);
    println!("job {} costs {} in {}", id.0, job.price(), Black.name());

    let in_color = Job { color: true, ..job.clone() }; // the rest comes from `job`
    println!("{in_color:?}");
    println!("in color it costs {}", in_color.price());
    println!("owner: {}", job.into_owner());
}
