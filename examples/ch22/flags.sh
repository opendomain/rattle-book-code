# One source file, three builds.
here=$(dirname "$0")
rustc --edition 2024 "$here/flags.rs" -o a 2>/dev/null
PAGE_LIMIT=9999 rustc --edition 2024 "$here/flags.rs" -o b 2>/dev/null
rustc --edition 2024 -C opt-level=3 --cfg feature_colour "$here/flags.rs" -o c 2>/dev/null
./a; ./b; ./c
