fn price(pages: u32, colour: bool) -> u32 {
    let rate = if colour { 25 } else { 5 };       // `if` is an expression
    let subtotal = pages * rate;
    let discount = {
        let tenth = subtotal / 10;
        if pages >= 100 { tenth } else { 0 }      // the block's value
    };
    subtotal - discount
}

fn first_over(pages: &[u8], limit: u8) -> Option<usize> {
    for (index, &p) in pages.iter().enumerate() {
        if p > limit {
            return Some(index);                    // early exit needs `return`
        }
    }
    None
}

fn main() {
    let jobs = [3u8, 12, 40];
    let mut total = 0u32;
    for &pages in &jobs {
        total += u32::from(pages);
    }
    println!("total pages: {total}");
    println!("price, mono: {}", price(total, false));
    println!("price, colour, 120 pages: {}", price(120, true));
    println!("first job over 10: {:?}", first_over(&jobs, 10));

    let total = total.to_string();                 // shadowing: a new binding
    println!("as text: {total} ({} characters)", total.len());

    let answer = 'search: loop {
        for n in 1.. {
            if n * n > 200 {
                break 'search n;                   // a loop can yield a value
            }
        }
    };
    println!("first square over 200: {answer} squared");
}
