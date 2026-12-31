// One clause, three kinds of arithmetic.
fn as_written(b: u8, p: u8) -> bool {
    u32::from(p) < u32::from(b) + 1 // ordinary whole numbers
}

fn in_bytes_wrapping(b: u8, p: u8) -> bool {
    p < b.wrapping_add(1) // 255 + 1 wraps to 0
}

fn run_time_form(b: u8, p: u8) -> bool {
    p <= b
}

fn main() {
    let pairs: Vec<(u8, u8)> = (0..=255).flat_map(|b| (0..=255).map(move |p| (b, p))).collect();
    let rules: [(&str, fn(u8, u8) -> bool); 3] = [
        ("as_written", as_written),
        ("in_bytes_wrapping", in_bytes_wrapping),
        ("run_time_form", run_time_form),
    ];
    for (name, rule) in rules {
        let admitted = pairs.iter().filter(|&&(b, p)| rule(b, p)).count();
        println!("{name:18} admits {admitted:6} of {}", pairs.len());
    }
    let lost: Vec<(u8, u8)> = pairs
        .iter()
        .copied()
        .filter(|&(b, p)| as_written(b, p) && !in_bytes_wrapping(b, p))
        .collect();
    let (first, last) = (lost[0], lost[lost.len() - 1]);
    println!("lost to wrapping: {} pairs, from {first:?} to {last:?}", lost.len());
}
