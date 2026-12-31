#[derive(Debug)]
struct Bounded<T, const N: usize> {
    items: Vec<T>,
}

impl<T, const N: usize> Bounded<T, N> {
    fn new() -> Self {
        Bounded { items: Vec::new() }
    }

    /// Gives the item back if there is no room for it.
    fn push(&mut self, item: T) -> Result<(), T> {
        if self.items.len() == N {
            return Err(item);
        }
        self.items.push(item);
        Ok(())
    }
}

fn main() {
    let mut tray: Bounded<String, 2> = Bounded::new();
    for name in ["report", "invoice", "poster"] {
        match tray.push(name.to_string()) {
            Ok(()) => println!("accepted {name}"),
            Err(back) => println!("full, returned {back}"),
        }
    }
    println!("{:?}", tray.items);
}
