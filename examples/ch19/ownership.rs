// A toy of the bookkeeping in a hand proof. It is not Rattle: it shows the idea
// that each step consumes what you own and gives something back.
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
struct Step {
    name: &'static str,
    needs: &'static [&'static str],
    gives: &'static [&'static str],
}

const WRITE: Step = Step { name: "write 7", needs: &["room p"], gives: &["p holds 7"] };
const READ: Step = Step { name: "read", needs: &["p holds 7"], gives: &["p holds 7", "got 7"] };
const FORGET: Step = Step { name: "forget", needs: &["p holds 7"], gives: &["room p"] };
const RELEASE: Step = Step { name: "release", needs: &["room p"], gives: &[] };

fn run(title: &str, have: &[&'static str], script: &[Step]) {
    let mut have: BTreeSet<&str> = have.iter().copied().collect();
    println!("{title}");
    for step in script {
        if let Some(missing) = step.needs.iter().find(|&n| !have.contains(n)) {
            let holding: Vec<&str> = have.into_iter().collect();
            println!("  stuck at {:?}: missing {missing:?}; holding {holding:?}", step.name);
            return;
        }
        for need in step.needs {
            have.remove(need);
        }
        have.extend(step.gives);
    }
    let holding: Vec<&str> = have.into_iter().collect();
    println!("  done; holding {holding:?}");
}

fn main() {
    run("write, read, tidy up:", &["room p"], &[WRITE, READ, FORGET, RELEASE]);
    run("read before writing:", &["room p"], &[READ]);
    run("use after release:", &["room p"], &[WRITE, FORGET, RELEASE, WRITE]);
}
