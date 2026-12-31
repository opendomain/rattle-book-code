struct Job { name: &'static str }

impl Drop for Job {
    fn drop(&mut self) { println!("    dropping {}", self.name); }
}

fn swallow(j: Job) { println!("  swallow has {}", j.name); }
fn pass(j: Job) -> Job { j }

fn main() {
    println!("start");
    let a = Job { name: "a" };
    let _b = Job { name: "b" };
    swallow(a);
    println!("after swallow");
    let c = pass(Job { name: "c" });
    let mut d = Job { name: "d" };
    println!("assigning over {}", d.name);
    d = c;
    println!("end of main, d is {}", d.name);
}
