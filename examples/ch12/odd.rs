struct Odd(u32);
impl PartialEq for Odd {
    fn eq(&self, other: &Self) -> bool { self.0 < other.0 }
}

fn main() {
    let (a, b) = (Odd(1), Odd(2));
    println!("a == b: {}   b == a: {}   a == a: {}", a == b, b == a, a == a);

    let jobs = [Odd(1), Odd(2)];
    println!("jobs contains 2:   {}", jobs.contains(&Odd(2)));
    println!("jobs contains 1:   {}", jobs.contains(&Odd(1)));

    let mut v = vec![Odd(3), Odd(2), Odd(1), Odd(1)];
    v.dedup();
    println!("after dedup:       {:?}", v.iter().map(|x| x.0).collect::<Vec<_>>());
}
