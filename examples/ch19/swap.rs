// Two ways to swap through raw pointers. What if both point at the same number?
/// # Safety
/// `p` and `q` must be valid for reads and writes.
unsafe fn swap_xor(p: *mut u32, q: *mut u32) {
    unsafe {
        *p ^= *q;
        *q ^= *p;
        *p ^= *q;
    }
}

/// # Safety
/// `p` and `q` must be valid for reads and writes.
unsafe fn swap_temp(p: *mut u32, q: *mut u32) {
    unsafe {
        let old = *p;
        *p = *q;
        *q = old;
    }
}

type Swap = unsafe fn(*mut u32, *mut u32);

fn main() {
    for (name, swap) in [("xor", swap_xor as Swap), ("temporary", swap_temp as Swap)] {
        let (mut a, mut b) = (3, 4);
        unsafe { swap(&raw mut a, &raw mut b) };
        let mut c = 5;
        let same = &raw mut c;
        unsafe { swap(same, same) };
        println!("{name:9}  two numbers: a={a} b={b}   one number twice: c={c}");
    }
}
