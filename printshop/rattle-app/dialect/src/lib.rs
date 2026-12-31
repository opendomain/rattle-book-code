// == Build pipeline and Rust dialect ==
// == Dialect compared with plain Rattle ==
// A `.rs` file is the dialect: no proofs asked for, panics on overflow and bad indices.
pub fn demo(xs: &[u32], i: usize, n: u32) -> u8 {
    let x = xs[i] + 1;
    (x + n) as u8
}

pub struct Temp {
    pub n: u8,
}
