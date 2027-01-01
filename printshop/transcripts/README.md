# Shared transcripts

Each `.txt` file is a list of commands for the finished shop, and the `.out` file beside it is everything the shop must say in reply. The Rust and Rattle applications read the same files, so they can be compared line by line, including the ledger after every command. Each fixture also requires a .status file containing the exact exit code; stderr must be empty. Commands use ASCII whitespace. An empty session is invalid.

| Command | Meaning |
| --- | --- |
| `open CREDIT` | open the shop; must come first |
| `submit ID PAGES` | ask for pages; sending it again gets the first answer |
| `print ID done\|refused\|timeout` | send a pending job once to a printer that answers this way |
| `cancel ID` | give back a pending (never sent) job's pages |
| `status ID` | where the job stands |
| `reconcile ID printed\|not-printed` | reconcile an unknown outcome after authoritative confirmation |

A line that is none of these ends the run with exit status 2.

Run one with `cargo run --bin shop < ../transcripts/lifecycle.txt` from `rust-app`, `bazel run //printshop:printshop.shop < ../transcripts/lifecycle.txt` from `rattle-app`.

The shared bounded model in `../model/lifecycle_v02.py` independently specifies identities and replay history. A test of one language does not prove the others.
