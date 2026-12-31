use std::collections::VecDeque;
use std::hint::black_box;
use std::time::Instant;

fn timed<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = f();
    println!("{label:34}{:>10.2} ms", start.elapsed().as_secs_f64() * 1000.0);
    out
}

fn main() {
    // Same result, different work. black_box stops the optimizer removing the loop.
    let n = 200_000_000u32;
    let a = timed("return n", || black_box(n));
    let b = timed("count up to n", || { let mut i = 0; while i < black_box(n) { i += 1; } i });
    assert_eq!(a, b);

    // "Remove the first job" until empty, two containers with one contract.
    for jobs in [20_000u32, 80_000] {
        let x = timed(&format!("Vec::remove(0), {jobs} jobs"), || {
            let mut q: Vec<u32> = (0..jobs).collect();
            let mut sum = 0u64;
            while !q.is_empty() { sum += u64::from(black_box(q.remove(0))); }
            sum
        });
        let y = timed(&format!("VecDeque::pop_front, {jobs} jobs"), || {
            let mut q: VecDeque<u32> = (0..jobs).collect();
            let mut sum = 0u64;
            while let Some(j) = q.pop_front() { sum += u64::from(black_box(j)); }
            sum
        });
        assert_eq!(x, y);
    }
}
