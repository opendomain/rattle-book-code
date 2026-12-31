// Print each step of unfolding `total`.
fn show(xs: &[u32], done: &str) {
    let pending = if xs.is_empty() {
        "[]".to_string()
    } else {
        let items: Vec<String> = xs.iter().map(u32::to_string).collect();
        format!("{} ∷ []", items.join(" ∷ "))
    };
    println!("    {done}total ({pending})");
    match xs {
        [] => println!("    {done}0"),
        [x, rest @ ..] => show(rest, &format!("{done}{x} + ")),
    }
}

fn main() {
    show(&[3, 12, 11], "");
}
