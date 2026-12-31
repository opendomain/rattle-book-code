// Report changes to the promises, separately from changes to the code.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

const CLAUSES: [&str; 11] = [
    "requires", "ensures", "canceled",
    "#[total]", "#[never_panics]", "#[partial]", "#[unconfined]",
    "#![total]", "#![never_panics]", "#![partial]", "#![unconfined]",
];

fn words(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The name after the first `fn` keyword on a line.
fn function_name(code: &str) -> Option<String> {
    let mut words = code
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty());
    words.find(|&w| w == "fn")?;
    words.next().map(str::to_string)
}

/// (function, clause) pairs: each clause belongs to the next or latest fn.
fn promises(text: &str) -> BTreeSet<(String, String)> {
    let mut found = BTreeSet::new();
    let mut waiting: Vec<String> = Vec::new();
    let mut current = String::from("(no function)");
    for line in text.lines() {
        let code = line.split("//").next().unwrap_or("");
        let start = code.trim_start();
        if let Some(name) = function_name(code) {
            current = name;
            found.extend(waiting.drain(..).map(|clause| (current.clone(), clause)));
        } else if CLAUSES.iter().any(|&c| start.starts_with(c)) {
            if start.starts_with('#') {
                waiting.push(code.trim().to_string()); // attributes come before their fn
            } else {
                found.insert((current.clone(), words(code)));
            }
        }
    }
    found
}

/// Build lines that turn proving off or admit assumptions.
fn switches(text: &str) -> BTreeSet<String> {
    let assigns = |code: &str, key: &str| {
        code.match_indices(key)
            .any(|(at, _)| code[at + key.len()..].trim_start().starts_with('='))
    };
    text.lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .filter(|code| {
            code.contains("unproved")
                || code.contains("axioms")
                || ["proved", "PROVED", "logic"].iter().any(|key| assigns(code, key))
        })
        .map(words)
        .collect()
}

fn files(root: &Path, dir: &Path, found: &mut BTreeSet<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            files(root, &path, found)?;
        } else {
            found.insert(path.strip_prefix(root).expect("under the root").to_path_buf());
        }
    }
    Ok(())
}

pub fn review(before: &Path, after: &Path) -> io::Result<Vec<(&'static str, String)>> {
    let mut names = BTreeSet::new();
    files(before, before, &mut names)?;
    files(after, after, &mut names)?;
    let mut report = Vec::new();
    for name in names {
        let old = fs::read_to_string(before.join(&name)).unwrap_or_default();
        let new = fs::read_to_string(after.join(&name)).unwrap_or_default();
        if old == new {
            continue;
        }
        let label = name.display();
        let is = |extension: &str| name.extension().is_some_and(|e| e == extension);
        let under = |folder: &str| name.components().any(|c| c.as_os_str() == folder);
        if is("rt") {
            let (was, now) = (promises(&old), promises(&new));
            for (function, clause) in was.difference(&now) {
                report.push(("PROMISE", format!("{label} {function}: removed  {clause}")));
            }
            for (function, clause) in now.difference(&was) {
                report.push(("PROMISE", format!("{label} {function}: added    {clause}")));
            }
        }
        if name.file_name().is_some_and(|f| f == "BUILD.bazel") {
            for switch in switches(&new).difference(&switches(&old)) {
                report.push(("SWITCH", format!("{label}: {switch}")));
            }
        }
        if name.starts_with("broken") || name.starts_with("scripts") || under("specs") {
            report.push(("GUARDED", format!("{label} was edited")));
        } else if is("antt") && under("proofs") {
            report.push(("proof", format!("{label} (checked by the machine)")));
        }
    }
    Ok(report)
}
