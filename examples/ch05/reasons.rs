#[derive(Debug, PartialEq)]
enum Bad { NoSpace, Owner, Pages }

fn parse(line: &str) -> Result<(u32, u8), Bad> {
    let (owner, pages) = line.split_once(' ').ok_or(Bad::NoSpace)?;
    let owner = owner.parse().map_err(|_| Bad::Owner)?;
    let pages = pages.parse().map_err(|_| Bad::Pages)?;
    Ok((owner, pages))
}

fn main() {
    for line in ["7 12", "712", "x 4", "7 300", "7 -1", "7  5", " 7 5"] {
        println!("{:8} {:?}", format!("{line:?}"), parse(line));
    }
}
