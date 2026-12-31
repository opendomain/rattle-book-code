// Record what a claim was made about, and later check that a tree still matches.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fs, io};

const WANTED: [&str; 7] = ["rt", "rs", "antt", "bazel", "toml", "lock", "sh"];

/// SHA-256, written out because the standard library does not provide it.
fn sha256(data: &[u8]) -> [u32; 8] {
    // The constants are the fractional bits of the roots of the first primes.
    let primes: Vec<u32> = (2..).filter(|n| (2..*n).all(|d| n % d != 0)).take(64).collect();
    let fraction = |x: f64| (x.fract() * 4_294_967_296.0) as u32;
    let k: Vec<u32> = primes.iter().map(|&p| fraction(f64::from(p).cbrt())).collect();
    let mut hash: [u32; 8] = std::array::from_fn(|i| fraction(f64::from(primes[i]).sqrt()));

    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend((data.len() as u64 * 8).to_be_bytes());

    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = [w[i - 16], s0, w[i - 7], s1].into_iter().fold(0, u32::wrapping_add);
        }
        let mut v = hash;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, h] = v;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ (!e & g);
            let t1 = [h, s1, choose, k[i], w[i]].into_iter().fold(0, u32::wrapping_add);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            v = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        hash = std::array::from_fn(|i| hash[i].wrapping_add(v[i]));
    }
    hash
}

/// File name (relative to `root`) to the first 16 hex digits of its hash.
pub fn digest(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default();
            if name == "target" {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| WANTED.iter().any(|&w| e == w))
                || name == "RATTLE_COMMIT"
            {
                let hash = sha256(&fs::read(&path)?);
                let relative = path.strip_prefix(root).expect("a file under the root");
                found.insert(relative.display().to_string(), format!("{:08x}{:08x}", hash[0], hash[1]));
            }
        }
    }
    Ok(found)
}

pub fn compare(published: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> Vec<String> {
    let names: BTreeSet<&String> = published.keys().chain(now.keys()).collect();
    names
        .into_iter()
        .filter_map(|name| match (published.get(name), now.get(name)) {
            (_, None) => Some(format!("removed  {name}")),
            (None, _) => Some(format!("added    {name}")),
            (old, new) => (old != new).then(|| format!("changed  {name}")),
        })
        .collect()
}
