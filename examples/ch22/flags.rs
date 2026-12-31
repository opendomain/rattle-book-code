const LIMIT: &str = match option_env!("PAGE_LIMIT") {
    Some(v) => v,
    None => "100",
};

fn main() {
    let checks = if cfg!(debug_assertions) { "on" } else { "off" };
    let extra = if cfg!(feature_colour) { "colour" } else { "mono" };
    println!("page limit {LIMIT:>4} | debug checks {checks:3} | {extra}");
}
