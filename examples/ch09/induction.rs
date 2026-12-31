// Claim: total (xs ++ ys) = total xs + total ys. Induction on xs has two cases.
mod defs;
use defs::total;

fn join(parts: &[&[u32]]) -> Vec<u32> {
    parts.concat()
}

fn main() {
    let ys = [5, 6];
    println!("base case, xs = []:");
    println!("    left  {}", total(&join(&[&[], &ys])));
    println!("    right {}", total(&[]) + total(&ys));

    println!("step: suppose it holds for rest, show it for x ∷ rest");
    let rest = [1, 2];
    for x in [0, 7] {
        let hypothesis = total(&join(&[&rest, &ys])) == total(&rest) + total(&ys);
        let line1 = total(&join(&[&[x], &rest, &ys])); // total ((x ∷ rest) ++ ys)
        let line2 = x + total(&join(&[&rest, &ys])); // unfold total once
        let line3 = x + (total(&rest) + total(&ys)); // use the hypothesis
        let line4 = total(&join(&[&[x], &rest])) + total(&ys); // fold total again
        println!("    x={x}: hypothesis {hypothesis}; lines {line1}, {line2}, {line3}, {line4}");
    }
}
