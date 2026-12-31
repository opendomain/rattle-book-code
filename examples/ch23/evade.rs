// Two changes that alter what is promised and slip past the guard.
mod guard;

use std::path::Path;
use std::{fs, io};

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let path = entry?.path();
        let target = to.join(path.file_name().expect("a named entry"));
        if path.is_dir() {
            copy(&path, &target)?;
        } else {
            fs::copy(path, target)?;
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let here = Path::new(file!()).canonicalize()?;
    let app = here.ancestors().nth(3).expect("the repository root").join("printshop/rattle-app");
    let tmp = std::env::temp_dir().join(format!("evade-{}", std::process::id()));
    let theirs = tmp.join("change");
    copy(&app, &theirs)?;

    let path = theirs.join("printshop/src/s05_reasoning.rt");
    let mut text = fs::read_to_string(&path)?;
    for (old, new) in [
        ("pub const LIMIT: u8 = 100;", "pub const LIMIT: u8 = 0;"),
        ("    prove! { l + r ≤ n };\n", ""),
    ] {
        assert!(text.contains(old), "edit no longer applies: {old:?}");
        text = text.replace(old, new);
    }
    fs::write(path, text)?;

    let found = guard::review(&app, &theirs)?;
    println!("changed: a constant that a clause cites, and a removed prove! line");
    if found.is_empty() {
        println!("guard reports: nothing");
    } else {
        println!("guard reports: {found:?}");
    }
    fs::remove_dir_all(tmp)
}
