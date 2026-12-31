// A binary search for the first page count that does not fit, two ways.
type Advance = fn(u32, u32, u32) -> (u32, u32); // low, high, answer

fn check(name: &str, advance: Advance) {
    for size in 1..40 {
        for answer in 0..=size {
            let (mut low, mut high) = (0, size);
            while low < high {
                let before = high - low; // the proposed measure
                (low, high) = advance(low, high, answer);
                if high - low >= before {
                    println!("{name}: measure stuck at low={low}, high={high}, answer={answer}");
                    return;
                }
            }
        }
    }
    println!("{name}: the measure fell on every turn");
}

fn good(low: u32, high: u32, answer: u32) -> (u32, u32) {
    let mid = (low + high) / 2;
    if mid < answer { (mid + 1, high) } else { (low, mid) }
}

fn careless(low: u32, high: u32, answer: u32) -> (u32, u32) {
    let mid = (low + high) / 2;
    if mid < answer { (mid, high) } else { (low, mid) } // mid, not mid + 1
}

fn main() {
    check("mid + 1", good);
    check("mid    ", careless);
}
