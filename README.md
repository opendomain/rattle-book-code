# Proven Code: example code

The example code for the book *Proven Code: Learning Rattle and Formal Verification*.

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

## The Rattle code

**None of the Rattle code here has been compiled or verified.** Expect errors. Some packages, such as those with `broken` in their names, are meant to fail their proofs. See `printshop/README.md` for how to build. Rattle itself is a research preview, not maintained and not security audited: do not rely on it for anything that matters.

## License

The code in `examples/intro/normalize` is adapted from the [Rattle guide](https://github.com/anthropics/rattle), Copyright 2026 Anthropic PBC, under the Apache License 2.0 (see `NOTICE` and `LICENSE-APACHE`). No license has been chosen yet for the rest of the code; all rights are reserved.
