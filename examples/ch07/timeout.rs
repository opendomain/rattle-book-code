// The request may be applied even when the reply is lost.
use std::collections::HashSet;

struct Server {
    balance: u32,
    seen: HashSet<&'static str>,
    replies_lost: u32,
}

impl Server {
    /// Returns false when the reply is lost, whether or not the charge happened.
    fn charge(&mut self, pages: u32, key: Option<&'static str>) -> bool {
        let is_new = match key {
            None => true,
            Some(key) => self.seen.insert(key),
        };
        if is_new {
            self.balance -= pages;
        }
        if self.replies_lost > 0 {
            self.replies_lost -= 1;
            return false; // timeout
        }
        true
    }
}

fn client(server: &mut Server, key: Option<&'static str>, attempts: u32) -> Option<u32> {
    (1..=attempts).find(|_| server.charge(12, key))
}

fn main() {
    for (label, key) in [("retry blindly", None), ("retry with a job key", Some("job-481"))] {
        for lost in [0, 1, 3] {
            let mut server = Server { balance: 40, seen: HashSet::new(), replies_lost: lost };
            let told = match client(&mut server, key, 3) {
                Some(tries) => format!("ok after {tries}"),
                None => "gave up".to_string(),
            };
            let charged = 40 - server.balance;
            println!("{label:22} replies lost {lost}: client {told:11} charged {charged}");
        }
    }
}
