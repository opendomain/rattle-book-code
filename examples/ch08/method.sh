here=$(cd "$(dirname "$0")" && pwd)
dir=$(mktemp -d)
sed 's|^    // fn run(|    fn run(|; s|^    //     for |        for |; s|^    // }$|    }|' "$here/method.rs" > "$dir/m.rs"
rustc --edition 2024 "$dir/m.rs" -o "$dir/m" -A warnings 2>&1 | grep -E '^error\['
rm -r "$dir"
