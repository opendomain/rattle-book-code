fn main() {
    let big: u32 = 300;
    println!("as u8:        {}", big as u8);
    println!("try_from:     {:?}", u8::try_from(big).map_err(|e| e.to_string()));
    let a: u8 = 200;
    let b: u8 = 100;
    println!("checked_add:  {:?}", a.checked_add(b));
    println!("wrapping_add: {}", a.wrapping_add(b));
    println!("widened:      {}", u16::from(a) + u16::from(b));
    println!("-7 / 2 = {}, -7 % 2 = {}", -7i32 / 2, -7i32 % 2);
    println!("i32::MIN / -1: {:?}", i32::MIN.checked_div(-1));
    let nan = 0.0_f64 / 0.0;
    println!("nan == nan:   {}", nan == nan);
    let sum: f64 = 0.1 + 0.2;
    println!("0.1 + 0.2 == 0.3: {}", sum == 0.3);
}
