// The compensating job again, now allowing TWO failures in one run.
fn compensating(fails: &[u32]) -> (u32, u32) {
    let mut step = 0;
    let mut ok = || {
        step += 1;
        !fails.contains(&step)
    };
    let (mut charged, mut printed) = (0, 0);
    if !ok() {
        return (charged, printed); // charge failed
    }
    charged = 12;
    if !ok() {
        // print failed
        if ok() {
            charged = 0; // refund
        }
        return (charged, printed);
    }
    printed = 12;
    ok(); // notify: ignored
    (charged, printed)
}

fn main() {
    let unfair = |fails: &[u32]| {
        let (charged, printed) = compensating(fails);
        charged != printed
    };
    let one: Vec<[u32; 1]> = (1..5).map(|a| [a]).filter(|f| unfair(f)).collect();
    let two: Vec<[u32; 2]> = (1..5)
        .flat_map(|a| (a + 1..5).map(move |b| [a, b]))
        .filter(|f| unfair(f))
        .collect();
    let show = |count: usize, found: String| {
        println!("{count} failure(s): unfair when steps {found} fail");
    };
    show(1, if one.is_empty() { "never".to_string() } else { format!("{one:?}") });
    show(2, if two.is_empty() { "never".to_string() } else { format!("{two:?}") });
}
