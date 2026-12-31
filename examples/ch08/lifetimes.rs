struct Line<'a> {
    owner: &'a str,
    pages: u8,
}

fn parse<'a>(text: &'a str) -> Option<Line<'a>> {
    let (owner, pages) = text.split_once(' ')?;
    Some(Line { owner, pages: pages.parse().ok()? })
}

fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let input = String::from("ada 12");
    let line = parse(&input).unwrap();
    println!("{} wants {}", line.owner, line.pages);
    println!("same memory: {}", line.owner.as_ptr() == input.as_ptr());

    let first = String::from("invoice");
    {
        let second = String::from("tax");
        println!("longer: {}", longer(&first, &second));
    }
}
