// The two definitions from specs/Lib.antt, written the same way in Rust.
pub fn total(xs: &[u32]) -> u32 {
    match xs {
        [] => 0,                              // total [] = 0
        [x, rest @ ..] => x + total(rest),    // total (x ∷ rest) = x + total rest
    }
}

#[allow(dead_code)] // not every program that includes this file uses it
pub fn above(limit: u32, xs: &[u32]) -> u32 {
    match xs {
        [] => 0,
        [x, rest @ ..] => u32::from(limit < *x) + above(limit, rest),
    }
}
