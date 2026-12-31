# Review notes for the Rust app

== src, specs, proofs, lemmas ==: Rust keeps code and tests in `src/` and `tests/`; there are no spec or proof files.
== Unproved modules and axioms ==: every `unsafe` block is in `s09_lowlevel.rs`.
== Proof results and assumptions ==: nothing is proved. The tests cover the cases they run.
== Machine assumptions ==: run on x86-64 Linux only.
== Catching shortcuts ==: require review of `tests/`, `scripts/` and any new `unsafe`.
== WSL2 setup ==: on Windows, `winget install Rustlang.Rustup`, or use the same commands inside WSL2.
== Trusted base ==: rustc, LLVM, the standard library and the machine.
== Known holes ==: see the rust-lang issues labelled I-unsound.
