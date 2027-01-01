//! Runs the command-line shop on each shared transcript and compares all it says, and how it
//! exits, with what the transcript expects.
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn every_transcript_matches() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../transcripts");
    let mut seen = 0;
    for entry in std::fs::read_dir(&folder).expect("the transcripts folder") {
        let input = entry.expect("a folder entry").path();
        if input.extension().is_none_or(|e| e != "txt") {
            continue;
        }
        let mut child = Command::new(env!("CARGO_BIN_EXE_shop"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the shop starts");
        let text = std::fs::read(&input).expect("the transcript");
        child
            .stdin
            .take()
            .expect("a pipe")
            .write_all(&text)
            .expect("writing");
        let done = child.wait_with_output().expect("the shop ends");
        let said = String::from_utf8(done.stdout).expect("text");
        let want = std::fs::read_to_string(input.with_extension("out")).expect("expected output");
        assert_eq!(said, want, "{}", input.display());
        let status: i32 = std::fs::read_to_string(input.with_extension("status"))
            .expect("expected exit status")
            .trim()
            .parse()
            .expect("integer exit status");
        assert!(
            done.stderr.is_empty(),
            "unexpected stderr: {}",
            input.display()
        );
        assert_eq!(done.status.code(), Some(status), "{}", input.display());
        seen += 1;
    }
    assert_eq!(seen, 6, "missing or unexpected transcript");
}
