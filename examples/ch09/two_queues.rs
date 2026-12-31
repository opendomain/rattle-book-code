// The morning queue and the afternoon queue, billed together or apart.
mod defs;
use defs::total;

fn main() {
    let days: [(&[u32], &[u32]); 3] = [(&[2, 3], &[5]), (&[], &[4, 4]), (&[7], &[])];
    for (morning, afternoon) in days {
        let apart = total(morning) + total(afternoon);
        let together = total(&[morning, afternoon].concat());
        println!("{morning:?} + {afternoon:?}: apart {apart}, together {together}");
    }
}
