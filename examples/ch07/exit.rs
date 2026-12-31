use std::process::ExitCode;

fn run(arg: &str) -> Result<u8, String> {
    let pages: u8 = arg.parse().map_err(|e| format!("bad page count {arg:?}: {e}"))?;
    20u8.checked_sub(pages).ok_or_else(|| format!("{pages} pages is more than the balance"))
}

fn main() -> ExitCode {
    let arg = std::env::args().nth(1).unwrap_or_default();
    match run(&arg) {
        Ok(left) => {
            println!("ok, {left} left");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
