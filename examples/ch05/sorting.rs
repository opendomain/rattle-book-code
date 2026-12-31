#[derive(Debug, Clone)]
struct Job { owner: &'static str, pages: u8, urgent: bool }

fn main() {
    let job = |owner, pages, urgent| Job { owner, pages, urgent };
    let mut jobs = vec![job("ada", 9, false), job("bo", 3, true),
                        job("cy", 9, true), job("di", 1, false)];
    let show = |label: &str, jobs: &[Job]| {
        let names: Vec<_> = jobs.iter().map(|j| j.owner).collect();
        println!("{label:14} {names:?}");
    };
    show("arrived", &jobs);
    jobs.sort_by_key(|j| j.pages);
    show("by pages", &jobs);
    jobs.sort_by_key(|j| !j.urgent);
    show("urgent first", &jobs);

    let mut sizes: Vec<u8> = jobs.iter().map(|j| j.pages).collect();
    sizes.sort_unstable();
    sizes.dedup();
    println!("sizes: {sizes:?}");
    println!("find 3: {:?}, find 4: {:?}", sizes.binary_search(&3), sizes.binary_search(&4));
    println!("steps: {:?}", sizes.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>());
}
