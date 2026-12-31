// Publish a manifest for the sample app, then make three quiet changes to a copy.
mod manifest;

use manifest::{compare, digest};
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

fn replace(path: &Path, old: &str, new: &str) -> io::Result<()> {
    let text = fs::read_to_string(path)?;
    fs::write(path, text.replacen(old, new, 1))
}

fn main() -> io::Result<()> {
    let here = Path::new(file!()).canonicalize()?;
    let root = here.ancestors().nth(3).expect("the repository root");
    let tmp = std::env::temp_dir().join(format!("tamper-{}", std::process::id()));
    let app = tmp.join("app");
    copy(&root.join("printshop/rattle-app"), &app)?;

    let published = digest(&app)?;
    println!("manifest covers {} files", published.len());
    let same = compare(&published, &digest(&app)?).is_empty();
    println!("untouched copy: {}", if same { "matches" } else { "DIFFERS" });

    replace(&app.join("printshop/BUILD.bazel"), "deps = [", "unproved = [\"s04_ledger\"],\n    deps = [")?;
    replace(&app.join("scripts/check.sh"), "exit 1; fi\ndone", "true; fi\ndone")?;
    fs::write(app.join("printshop/proofs/Extra.antt"), "-- new\n")?;
    for line in compare(&published, &digest(&app)?) {
        println!("{line}");
    }
    fs::remove_dir_all(tmp)
}
