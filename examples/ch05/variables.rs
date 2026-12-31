// Shadowing, constants, compound types and loops that hand back a value.
const PAGE_PRICE_CENTS: u32 = 10;

fn main() {
    let pages = " 12 ";
    let pages: u32 = pages.trim().parse().expect("a number"); // a new `pages`, a new type

    let (count, cost) = (pages, pages * PAGE_PRICE_CENTS); // a tuple, taken apart
    println!("{count} pages cost {cost} cents");

    let week: [u32; 5] = [3, 0, 8, 1, 4]; // an array: the length is part of the type
    println!("days {}, busiest {:?}, sixth {:?}", week.len(), week.iter().max(), week.get(5));

    let ratio = f64::from(cost) / 3.0; // floating point is approximate
    println!("a third is {ratio:.3}");

    let letter: char = 'é';
    println!("'{letter}' takes {} bytes in UTF-8", letter.len_utf8());

    let found = 'search: {
        for (day, &load) in week.iter().enumerate() {
            for job in 1..=load {
                if job == 5 {
                    break 'search Some(day); // leaves both loops, with a value
                }
            }
        }
        None
    };
    println!("first day with a fifth job: {found:?}");
}
