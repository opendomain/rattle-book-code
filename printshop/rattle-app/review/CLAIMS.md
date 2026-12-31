# What is claimed

== Proof results and assumptions ==: nothing is proved or compiled yet. Record results here after a proved build.
== Independent check ==: a reviewer clones fresh, writes their own caller and clause, and runs `scripts/check.sh`.
== Machine assumptions ==: x86-64 Linux, x86-64-v3 or later.
== Trusted base ==: AnTT, the source-to-MIR front end, the theorem statements, the machine and Linux model, the rattle binary, Bazel, and any axioms.
== Known holes ==: read `docs/THREAT_MODEL_DETAILS.md` in the repository before relying on a result.
== SIMD ==: not in this app. The library path was not confirmed, so the sample stays in the book draft only.
