// The `?` operator, a combined error type and `Box<dyn Error>`.
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum OrderError {
    NotANumber(ParseIntError),
    TooLarge { pages: u32 },
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::NotANumber(_) => write!(f, "that is not a page count"),
            OrderError::TooLarge { pages } => write!(f, "{pages} pages is over the limit"),
        }
    }
}

impl Error for OrderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            OrderError::NotANumber(cause) => Some(cause),
            OrderError::TooLarge { .. } => None,
        }
    }
}

impl From<ParseIntError> for OrderError {
    fn from(cause: ParseIntError) -> Self {
        OrderError::NotANumber(cause)
    }
}

fn pages(text: &str) -> Result<u32, OrderError> {
    let pages: u32 = text.parse()?; // on error: convert with `From`, then return
    if pages > 100 {
        return Err(OrderError::TooLarge { pages });
    }
    Ok(pages)
}

fn total(lines: &[&str]) -> Result<u32, Box<dyn Error>> {
    let mut sum = 0u32;
    for line in lines {
        sum = sum.checked_add(pages(line)?).ok_or("the total does not fit")?;
    }
    Ok(sum)
}

fn main() {
    for lines in [&["3", "4"][..], &["3", "four"], &["3", "400"]] {
        match total(lines) {
            Ok(sum) => println!("total {sum}"),
            Err(error) => match error.source() {
                Some(cause) => println!("{error} ({cause})"),
                None => println!("{error}"),
            },
        }
    }
}
