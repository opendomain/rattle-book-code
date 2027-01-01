# Shared test cases

One file per stage that states a business rule in examples. Both applications are tested against these files.

- Rust reads them directly: `rust-app/tests/cases_sNN.rs`.
- Rattle cannot read a file while it is being checked, so `tools/cases.py` writes `rattle-app/printshop/src/cases.rt` from them. CI fails if that file is out of date. The Rattle tests have not been compiled or run.

A line is one case. Words are separated by spaces. `#` starts a comment.

| File | Line |
| --- | --- |
| `s01.txt` | `try_debit AVAILABLE PAGES LEFT-or-none`, `fits AVAILABLE PAGES true-or-false`, `try_debit_with_fee AVAILABLE PAGES LEFT-or-none`, `midpoint LOW HIGH MIDDLE` |
| `s02.txt` | `admit BALANCE PAGES LEFT-or-Empty-or-TooLarge-or-NoCredit` |
| `s04.txt` | `hold CREDIT PAGES yes-or-no AVAILABLE RESERVED`, `cancel_twice CREDIT PAGES AVAILABLE RESERVED`, `settled_then_cancel CREDIT PAGES AVAILABLE RESERVED` |
| `s06.txt` | `submit CREDIT ID:PAGES,... OUTCOME,... AVAILABLE RESERVED` |
| `s07.txt` | `print CREDIT PAGES REPLY AVAILABLE RESERVED` |
