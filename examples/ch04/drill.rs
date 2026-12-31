// Six claims. Predict each answer before you run it.
mod goals;
use goals::check;

fn main() {
    let ab = ["a", "b"];
    println!("{}", check("A  a - b <= a", &ab, &[|v| v[1] <= v[0]], |v| v[0] - v[1] <= v[0]));
    println!("{}", check("B  a / b <= a", &ab, &[|v| v[1] != 0], |v| v[0] / v[1] <= v[0]));
    println!("{}", check("C  (a / 2) * 2 == a", &["a"], &[], |v| (v[0] / 2) * 2 == v[0]));
    println!("{}", check("D  max - min < 256", &ab, &[], |v| v[0].max(v[1]) - v[0].min(v[1]) < 256));
    println!("{}", check("E  a % b < b", &ab, &[|v| v[1] != 0], |v| v[0] % v[1] < v[1]));
    println!("{}", check("F  a + 1 > a, in a byte", &["a"], &[], |v| (v[0] + 1) % 256 > v[0]));
}
