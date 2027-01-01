# Proven Code: example code

The example code for the book *Proven Code: Formal Verification with Rattle*.

## What is here

| Folder | Contents |
| --- | --- |
| `examples/` | short programs, by chapter (`ch01` is Chapter 1) |
| `printshop/` | the print shop, the book's running program, in Rust and in Rattle, with a checkpoint for each stage |

## Running the Rust

Most files under `examples/` are single programs. With Rust 1.100 or later:

    rustc --edition 2024 examples/ch05/values.rs -o /tmp/values && /tmp/values

A few hold tests (add `--test`), or are modules of another file. `ch02/forge.rs` is meant not to compile. For the print shop:

    cd printshop/rust-app
    cargo run
    cargo test

## What to run for each chapter

[examples/README.md](examples/README.md) lists the paths for each chapter, the command for each and what should happen.

## Check everything

Every push runs two workflows. `rust` compiles and runs all the Rust, and compares what it prints with the book. To do the same, with Rust 1.100.1:

    python3 tools/check_all.py

`rattle` builds, tests and proves the Rattle targets with the pinned compiler. To do the same on x86-64 Linux:

    sh tools/ci_setup.sh          # clones Rattle beside this folder and fetches a hash-checked compiler
    python3 tools/verify.py       # every target; results in records/verified.json, logs in build/

`BOOK_COMMIT` records the version of the book this code was copied from, and `RATTLE_COMMIT` the compiler's source.

A `FAIL` means the target did not do what `tools/verify.py` expects of it, including a proof that is not finished yet. Read the latest run before relying on any result. The examples that are meant to fail (those with `broken` in their names, and `examples/ch04/hole`) pass only when they fail with the expected message. With a compiler you built yourself, add `--any-compiler`. Rattle itself is a research preview, not maintained and not security audited: do not rely on it for anything that matters.

## License

The example code is Copyright 2026 Ric Johnson and licensed under the [Apache License 2.0](LICENSE). This covers the code in this repository, not the text of the book.

The code in `examples/intro/normalize` is adapted from the [Rattle guide](https://github.com/anthropics/rattle), Copyright 2026 Anthropic PBC, under the same license. See `NOTICE`.
