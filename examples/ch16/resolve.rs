// Settle unknown jobs by asking the device about them, by job id.
use std::collections::HashMap;

fn resolve(job: &str, asked: u32, log: Option<&HashMap<&str, u32>>) -> (String, &'static str) {
    let Some(log) = log else {
        return ("keep held".to_string(), "device unreachable");
    };
    let Some(&printed) = log.get(job) else {
        return ("keep held".to_string(), "device has no record: ask a person");
    };
    if printed == asked {
        ("settle 4".to_string(), "all pages came out")
    } else if printed == 0 {
        ("release 4".to_string(), "nothing came out")
    } else {
        (format!("settle {printed}, release {}", asked - printed), "part came out")
    }
}

fn main() {
    // job-4 is not known to the device
    let device_log = HashMap::from([("job-1", 4), ("job-2", 0), ("job-3", 2)]);
    for job in ["job-1", "job-2", "job-3", "job-4"] {
        let (action, why) = resolve(job, 4, Some(&device_log));
        println!("{job}: {action:22} ({why})");
    }
    let (action, why) = resolve("job-1", 4, None);
    println!("job-1: {action:22} ({why})");
}
