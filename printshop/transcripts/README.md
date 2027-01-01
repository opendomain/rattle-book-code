# Shared transcripts

Each `.txt` file is a list of commands for the finished shop, and the `.out` file beside it is everything the shop must say in reply. The Rust and Blood applications read the same files, so they can be compared line by line, including the ledger after every command. The Rattle application does not have this program yet.

| Command | Meaning |
| --- | --- |
| `open CREDIT` | open the shop; must come first |
| `submit ID PAGES` | ask for pages; sending it again gets the first answer |
| `print ID done\|refused\|timeout` | send a held job to a printer that answers this way |
| `cancel ID` | give back a pending job's pages |
| `status ID` | where the job stands |
| `reconcile ID printed\|not-printed` | settle a job after looking in the output tray |

A line that is none of these ends the run with exit status 2.

Run one with `cargo run --bin shop < ../transcripts/lifecycle.txt` from `rust-app`, or `blood run printshop.shop.main < ../transcripts/lifecycle.txt` from `blood-app`.
