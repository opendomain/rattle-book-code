// Four candidate preconditions for the body `available - pages`.
fn main() {
    let preconditions: [(&str, fn(i64, i64) -> bool); 4] = [
        ("p < b + 1", |b, p| p < b + 1),
        ("p < b", |b, p| p < b),
        ("p <= b + 1", |b, p| p <= b + 1),
        ("nothing", |_, _| true),
    ];
    println!("{:12} {:>8} {:>9} {:>8}", "requires", "admitted", "underflow", "shut out");
    for (name, requires) in preconditions {
        let (mut admitted, mut underflow, mut shut_out) = (0, 0, 0);
        for b in 0..256 {
            for p in 0..256 {
                if requires(b, p) {
                    admitted += 1;
                    underflow += i64::from(p > b);
                } else {
                    shut_out += i64::from(p <= b);
                }
            }
        }
        println!("{name:12} {admitted:8} {underflow:9} {shut_out:8}");
    }
}
