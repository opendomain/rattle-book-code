# Checkpoints

`stageNN` holds both applications as they stand at the end of stage N. Start a stage from the folder before it, and compare your result with its own folder.

- Rust: `cd stageNN/rust && cargo test && cargo run`
- Rattle (not compiled or run): run `../../rattle-app/scripts/setup.sh` once, then `cd stageNN/rattle-app && bazel build //printshop:printshop`

These folders are generated from the finished applications. They show the final form of each stage's code, not the drafts along the way.
