//! Stage 9: raw memory, C, and speed.
use crate::s01_pages::midpoint;

// == Raw pointers ==
/// # Safety
/// `index` must be below `bytes.len()`.
pub unsafe fn byte_at(bytes: &[u8], index: usize) -> u8 {
    // SAFETY: the caller promises `index < bytes.len()`.
    unsafe { *bytes.as_ptr().add(index) }
}
pub fn checked_byte(bytes: &[u8], index: usize) -> Option<u8> {
    // SAFETY: the index is checked first.
    (index < bytes.len()).then(|| unsafe { byte_at(bytes, index) })
}

// == Goals and scripts ==
/// Writes and reads through a raw pointer. Only review says this is sound.
pub fn write_then_read() -> u8 {
    let mut byte = 0u8;
    let p = &raw mut byte;
    // SAFETY: `p` points to a live local that nothing else is using.
    unsafe {
        p.write(7);
        p.read()
    }
}

// == Foreign functions ==
// SAFETY: C declares `abs` this way.
unsafe extern "C" {
    fn abs(x: i32) -> i32;
}

/// C leaves `abs(i32::MIN)` undefined, so that one input is refused here.
pub fn c_abs(x: i32) -> Option<i32> {
    // SAFETY: the only input that C leaves undefined is excluded.
    (x != i32::MIN).then(|| unsafe { abs(x) })
}

// == Axioms and their risk ==
/// # Safety
/// `n` must be below 10. A false promise is undefined behavior.
pub unsafe fn assume_small(n: u8) -> u8 {
    if n >= 10 {
        // SAFETY: the caller promised `n < 10`, so this is never reached.
        unsafe { std::hint::unreachable_unchecked() }
    }
    n
}

// == Generics ==
pub fn pick<T>(first: T, _second: T) -> T {
    first
}

// == SIMD ==
pub fn add_lanes(a: [u8; 16], b: [u8; 16]) -> [u8; 16] {
    std::array::from_fn(|i| a[i].wrapping_add(b[i]))
}

// == What contracts omit ==
/// Same answers as `midpoint`, far slower: a result rule cannot tell them apart.
pub fn slow_midpoint(low: u32, high: u32) -> u32 {
    let (mut a, mut b) = (low, high);
    while b - a > 1 {
        a += 1;
        b -= 1;
    }
    assert_eq!(a, midpoint(low, high));
    a
}

// == C# client and its boundary ==
#[unsafe(no_mangle)]
pub extern "C" fn printshop_debit(available: u8, pages: u8) -> i16 {
    crate::s01_pages::try_debit(available, pages).map_or(-1, i16::from)
}

/// Sets the byte to zero through a raw pointer.
pub fn clear(target: &mut u8) {
    // SAFETY: the pointer comes from a live `&mut u8`, and nothing else can use it meanwhile.
    unsafe { *(target as *mut u8) = 0 }
}

/// Counts up to `n`: the same answer as `n`, far slower.
pub fn slow_identity(n: u32) -> u32 {
    let mut i = 0;
    while i < n {
        i += 1;
    }
    i
}

/// A client sends one byte; it is parsed here.
pub fn parse_pages(bytes: &[u8]) -> Option<u8> {
    if bytes.len() == 1 {
        Some(bytes[0])
    } else {
        None
    }
}

pub fn run() {
    let mut byte = 9u8;
    clear(&mut byte);
    let _m = midpoint(slow_identity(2), 8);
}
