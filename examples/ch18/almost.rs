// "abs(x) is never negative": an assumption about a 32-bit machine routine.
fn machine_abs(x: i32) -> i32 {
    x.wrapping_abs() // two's complement, 32 bits
}

fn main() {
    let samples: Vec<i32> = (-100_000..=100_000).chain([i32::MAX, -i32::MAX]).collect();
    let negative = samples.iter().filter(|&&x| machine_abs(x) < 0).count();
    println!("negative results in {} sampled inputs: {negative}", samples.len());
    println!("machine_abs({}) = {}", i32::MIN, machine_abs(i32::MIN));
}
