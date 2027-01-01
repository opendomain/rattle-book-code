// Break the Rust print shop on purpose, one change at a time, and see whether
// its tests notice.
use std::path::Path;
use std::process::Command;
use std::{fs, io};

const MUTANTS: [(&str, &str, &str, &str); 12] = [
    ("s04_ledger.rs", "if self.closed.iter().any(|&(seen, _)| seen == id) {", "if false {",
     "cancel: allow a second refund"),
    ("s06_requests.rs", "if pages == first_pages {", "if pages >= first_pages {",
     "retry: conflict check loosened"),
    ("s06_requests.rs", "self.seen.insert(id, (pages, accepted));",
     "if accepted { self.seen.insert(id, (pages, true)); }",
     "retry: forget refusals"),
    ("s07_printer.rs", "Reply::TimedOut => {}", "Reply::TimedOut => { ledger.release_job(id); }",
     "printer: refund on silence"),
    ("s05_reasoning.rs", "if x > limit {", "if x >= limit {",
     "count_above: off by one"),
    ("s05_reasoning.rs", "(pages < balance).then", "(pages <= balance).then",
     "debit_strict: allow last page"),
    ("s01_pages.rs", "(pages <= available).then", "(pages < available).then",
     "try_debit: refuse the last page"),
    ("s02_jobs.rs", "if pages == 0 {\n        return Err(Refusal::Empty);\n    }", "",
     "admit: accept an empty job"),
    ("s02_jobs.rs", "if pages > MAX_JOB {", "if pages >= MAX_JOB {",
     "admit: refuse the largest job"),
    ("s04_ledger.rs", "self.reserved += pages;", "",
     "reserve: lose the hold"),
    ("s04_ledger.rs", "ledger.closed.push((job.id, Stage::Cancelled));", "",
     "cancel: forget the job id"),
    ("s06_requests.rs", "admit(self.ledger.model().0, pages).is_ok() && ", "",
     "submit: skip the admission rules"),
];

/// Copy a source tree, leaving out the named files and folders.
fn copy(from: &Path, to: &Path, skip: &[&str]) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|&s| name == *s) {
            continue;
        }
        if entry.path().is_dir() {
            copy(&entry.path(), &to.join(&name), skip)?;
        } else {
            fs::copy(entry.path(), to.join(&name))?;
        }
    }
    Ok(())
}

/// `before` leaves out the tests written afterwards.
pub fn run(app: &Path, before: bool) -> io::Result<()> {
    let tmp = std::env::temp_dir().join(format!("mutate-{}", std::process::id()));
    let work = tmp.join("app");
    // The shared case files and their tests were also written afterwards.
    let skip: &[&str] = if before {
        &[
            "target",
            "gaps.rs",
            "cases_s01.rs",
            "cases_s02.rs",
            "cases_s04.rs",
            "cases_s06.rs",
            "cases_s07.rs",
            "transcripts.rs",
        ]
    } else {
        &["target"]
    };
    let unchanged = ("", "", "", "unchanged program");
    for (name, old, new, label) in [unchanged].into_iter().chain(MUTANTS) {
        if work.exists() {
            fs::remove_dir_all(&work)?;
        }
        copy(app, &work, skip)?;
        copy(&app.join("../cases"), &tmp.join("cases"), &[])?; // shared with Rattle
        copy(&app.join("../transcripts"), &tmp.join("transcripts"), &[])?; // shared with Blood
        if !name.is_empty() {
            let path = work.join("src").join(name);
            let text = fs::read_to_string(&path)?;
            assert_eq!(text.matches(old).count(), 1, "mutation no longer applies: {label}");
            fs::write(&path, text.replace(old, new))?;
        }
        let tests = Command::new("cargo")
            .args(["test", "--offline", "--quiet"])
            .current_dir(&work)
            .env("CARGO_TARGET_DIR", tmp.join("target"))
            .output()?;
        let verdict = if String::from_utf8_lossy(&tests.stderr).contains("could not compile") {
            "did not compile"
        } else if tests.status.success() {
            "tests pass"
        } else {
            "tests FAIL"
        };
        println!("{label:34} {verdict}");
    }
    fs::remove_dir_all(tmp)
}

fn main() -> io::Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let app = arguments.first().expect("usage: mutate <app directory> [--before]");
    run(Path::new(app), arguments.iter().any(|a| a == "--before"))
}
