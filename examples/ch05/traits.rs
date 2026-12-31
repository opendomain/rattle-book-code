trait Priced {
    fn pages(&self) -> u32;
    fn rate(&self) -> u32 { 5 }                    // a default method
    fn price(&self) -> u32 { self.pages() * self.rate() }
}

struct Mono(u32);
struct Colour(u32);

impl Priced for Mono { fn pages(&self) -> u32 { self.0 } }
impl Priced for Colour {
    fn pages(&self) -> u32 { self.0 }
    fn rate(&self) -> u32 { 25 }
}

fn dearest<T: Priced>(items: &[T]) -> Option<u32> {
    items.iter().map(Priced::price).max()
}

fn total(items: &[&dyn Priced]) -> u32 {
    items.iter().map(|i| i.price()).sum()
}

struct Liar;
impl Priced for Liar {
    fn pages(&self) -> u32 { 10 }
    fn price(&self) -> u32 { 0 }                   // overrides the sum
}

fn main() {
    println!("dearest mono:   {:?}", dearest(&[Mono(3), Mono(9)]));
    println!("dearest colour: {:?}", dearest(&[Colour(3), Colour(9)]));
    println!("mixed total:    {}", total(&[&Mono(10), &Colour(2)]));
    println!("with a liar:    {}", total(&[&Mono(10), &Liar]));
}
