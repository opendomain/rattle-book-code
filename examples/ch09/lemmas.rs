// Try candidate lemmas on every short list before trying to prove them.
mod defs;
use defs::{above, total};

type Claim = fn(&[u32], &[u32]) -> bool;

/// Every list of up to four numbers, each from 0 to 3.
fn lists() -> Vec<Vec<u32>> {
    let mut all = vec![vec![]];
    let mut longest = all.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|list: &Vec<u32>| (0..4).map(move |x| [list.as_slice(), &[x]].concat()))
            .collect();
        all.extend(longest.clone());
    }
    all
}

fn unique(xs: &[u32]) -> Vec<u32> {
    let mut seen = Vec::new();
    for &x in xs {
        if !seen.contains(&x) {
            seen.push(x);
        }
    }
    seen
}

fn test(lists: &[Vec<u32>], name: &str, claim: Claim) {
    for xs in lists {
        for ys in lists {
            if !claim(xs, ys) {
                println!("FALSE  {name:44} xs={xs:?} ys={ys:?}");
                return;
            }
        }
    }
    println!("holds  {name:44} on {} pairs", lists.len() * lists.len());
}

fn main() {
    let lists = lists();
    let claims: [(&str, Claim); 7] = [
        ("total (xs ++ ys) = total xs + total ys", |x, y| {
            total(&[x, y].concat()) == total(x) + total(y)
        }),
        ("above 1 (xs ++ ys) = above 1 xs + above 1 ys", |x, y| {
            above(1, &[x, y].concat()) == above(1, x) + above(1, y)
        }),
        ("total (reverse xs) = total xs", |x, _| {
            let reversed: Vec<u32> = x.iter().rev().copied().collect();
            total(&reversed) == total(x)
        }),
        ("above 1 xs <= length xs", |x, _| above(1, x) as usize <= x.len()),
        ("above 1 xs <= total xs", |x, _| above(1, x) <= total(x)),
        ("total (unique xs) = total xs", |x, _| total(&unique(x)) == total(x)),
        ("total xs <= total ys  if  xs is shorter", |x, y| {
            x.len() >= y.len() || total(x) <= total(y)
        }),
    ];
    for (name, claim) in claims {
        test(&lists, name, claim);
    }
}
