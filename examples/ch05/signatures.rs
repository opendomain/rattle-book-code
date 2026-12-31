// Generic code in signatures: bounds, `where`, `impl Trait` and blanket implementations.
use std::fmt::Display;

trait Priced {
    fn cents(&self) -> u64;
}

trait Receipt {
    fn receipt(&self) -> String;
}

/// A blanket implementation: every type that has a price and a name gets a receipt.
impl<T: Priced + Display> Receipt for T {
    fn receipt(&self) -> String {
        format!("{self}: {} cents", self.cents())
    }
}

struct Poster;

impl Display for Poster {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("poster")
    }
}

impl Priced for Poster {
    fn cents(&self) -> u64 {
        250
    }
}

fn dearest<'a, T>(items: &'a [T]) -> Option<&'a T>
where
    T: Priced,
{
    items.iter().max_by_key(|item| item.cents())
}

/// `impl Trait` in return position: "some iterator", without naming its type.
fn prices(items: &[impl Priced]) -> impl Iterator<Item = u64> {
    items.iter().map(Priced::cents)
}

fn main() {
    let posters = [Poster, Poster];
    println!("{}", posters[0].receipt());
    println!("total {}", prices(&posters).sum::<u64>());
    println!("dearest {:?}", dearest(&posters).map(Priced::cents));
}
