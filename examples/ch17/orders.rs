// Every order in which n workers can each do "read" then "write".
fn orders(remaining: &mut Vec<u8>, order: &mut Vec<usize>, all: &mut Vec<Vec<usize>>) {
    if remaining.iter().all(|&steps| steps == 0) {
        all.push(order.clone());
    }
    for worker in 0..remaining.len() {
        if remaining[worker] > 0 {
            remaining[worker] -= 1;
            order.push(worker);
            orders(remaining, order, all);
            order.pop();
            remaining[worker] += 1;
        }
    }
}

fn main() {
    for n in [2, 3, 4] {
        let mut all = Vec::new();
        orders(&mut vec![2; n], &mut Vec::new(), &mut all);
        let mut lost = 0;
        for order in &all {
            let (mut count, mut local) = (0, vec![None; n]);
            for &worker in order {
                match local[worker] {
                    None => local[worker] = Some(count), // read
                    Some(seen) => count = seen + 1,      // write
                }
            }
            if count != n {
                lost += 1;
            }
        }
        let share = 100.0 * f64::from(lost) / all.len() as f64;
        println!("{n} workers: {:4} orders, {lost:4} lose an update ({share:.0}%)", all.len());
    }
}
