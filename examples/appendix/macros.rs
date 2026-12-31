// The Rust form of the counter macro, with each generated contract written as an assertion.
macro_rules! counters {
    ($($name:ident: $integer:ty, $limit:literal;)*) => {$(
        pub fn $name(count: $integer) -> Option<$integer> {
            let result = if count < $limit { Some(count + 1) } else { None };
            if count < $limit {
                assert_eq!(result, Some(count + 1), "ensures more: result is Some (count + 1)");
            }
            if $limit <= count {
                assert_eq!(result, None, "ensures full: result is None");
            }
            result
        }
    )*};
}

counters! { next_small: u8, 255; next_large: u16, 65535; }

fn main() {
    println!("small: {:?} {:?} {:?}", next_small(0), next_small(254), next_small(255));
    println!("large: {:?} {:?} {:?}", next_large(0), next_large(65534), next_large(65535));
}
