//! Stage 10: making the whole thing reviewable.
use crate::s01_pages::try_debit;

// == What macros can and can't do ==
// == Reading the result ==
// Expand with the cargo-expand add-on to read what each line became.
macro_rules! counters {
    ($($name:ident: $int:ty;)*) => {$(
        pub fn $name(count: $int) -> Option<$int> { count.checked_add(1) }
    )*};
}
counters! { next_small: u8; next_large: u16; }

// == Where assistants help ==
// == Reviewing contracts ==
/// An assistant may draft this. A person checks the boundary.
pub fn last_page_is_spendable() -> bool {
    try_debit(1, 1) == Some(0)
}

// == Dialect compared with plain Rattle ==
pub fn dialect_like(xs: &[u32], i: usize, n: u32) -> u8 {
    let x = xs[i] + 1; // panics on a bad index, and on overflow in debug
    (x + n) as u8 // truncates
}

// == Symbols and examples ==
// == Contract syntax ==
/// Run-time stand-ins for "and", "or" and "implies".
pub fn symbols(a: u8, b: u8) -> u8 {
    assert!(a == 0 || b == 0 || a.min(b) > 0);
    assert!(a < b || b <= a);
    assert!(a != 0 || a.checked_mul(b) == Some(0));
    a
}

/// The caller must ensure `p <= b`.
pub fn spend(b: u8, p: u8) -> u8 {
    assert!(p <= b);
    b - p
}

pub fn wraps(n: u8) -> u8 {
    n.wrapping_add(1)
}

pub fn run() {
    let _next = next_small(1);
    let _left = spend(1, 1);
}
