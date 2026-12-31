fn main() {
    let jobs = [3u8, 5, 40, 2, 1];

    let mut it = jobs.iter();
    let small: Vec<_> = it.by_ref().take_while(|&&p| p < 10).collect();
    let rest: Vec<_> = it.collect();
    println!("taken {small:?}, left {rest:?}");

    println!("map    size_hint: {:?}", jobs.iter().map(|p| p + 1).size_hint());
    println!("filter size_hint: {:?}", jobs.iter().filter(|&&p| p > 2).size_hint());

    let mut seen = 0;
    let _lazy = jobs.iter().map(|p| { seen += 1; *p });
    println!("closure calls before anything is consumed: {seen}");

    println!("zip stops early: {:?}", jobs.iter().zip(["ann", "bo"]).collect::<Vec<_>>());
}
