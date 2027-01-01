// == Build pipeline and Rust dialect ==
// == Dialect compared with plain Rattle ==
// A `.rs` file is the dialect: no contracts. It is still proved safe, and bad indices panic.
pub fn demo(xs: &[u32], i: usize, n: u32) -> u8 {
    let x = xs[i] + 1;
    (x + n) as u8
}

pub struct Temp {
    pub n: u8,
}
