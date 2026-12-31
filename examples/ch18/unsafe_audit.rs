// List every `unsafe` in a source tree and whether a reason is written near it.
use std::path::{Path, PathBuf};

/// Every .rs and .rt file under `dir`.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            sources(&path, found)?;
        } else if path.extension().is_some_and(|e| e == "rs" || e == "rt") {
            found.push(path);
        }
    }
    Ok(())
}

fn uses_unsafe(code: &str) -> bool {
    !code.contains("unsafe(no_mangle)")
        && code
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|word| word == "unsafe")
}

fn main() -> std::io::Result<()> {
    let root = std::env::args().nth(1).expect("usage: unsafe_audit <directory>");
    let mut paths = Vec::new();
    sources(Path::new(&root), &mut paths)?;
    paths.sort();
    for path in paths {
        let text = std::fs::read_to_string(&path)?;
        let lines: Vec<&str> = text.lines().collect();
        for (number, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if !uses_unsafe(code) {
                continue;
            }
            let above = lines[number.saturating_sub(3)..number].join("\n");
            let below = lines[number..lines.len().min(number + 3)].join("\n");
            let reason = if below.contains("requires") {
                "contract"
            } else if above.contains("SAFETY") || above.contains("# Safety") {
                "reason"
            } else {
                "NO REASON"
            };
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let shown: String = line.trim().chars().take(58).collect();
            println!("{reason:9} {name}:{}: {shown}", number + 1);
        }
    }
    Ok(())
}
