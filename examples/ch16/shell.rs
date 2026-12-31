// Arguments, an environment variable, a file, and errors on standard error.
use std::error::Error;
use std::{env, fs, process};

fn run(args: &[String]) -> Result<u32, Box<dyn Error>> {
    let path = args.first().ok_or("usage: shell FILE")?;
    let limit: u32 = match env::var("PAGE_LIMIT") {
        Ok(text) => text.parse()?,
        Err(_) => 100,
    };
    let mut total = 0;
    for line in fs::read_to_string(path)?.lines() {
        let pages: u32 = line.trim().parse()?;
        if pages <= limit {
            total += pages;
        } else {
            eprintln!("skipped a job of {pages} pages");
        }
    }
    Ok(total)
}

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect(); // the first is the program
    if args.is_empty() {
        // Make a sample file, so that the program runs with no arguments.
        let path = env::temp_dir().join(format!("jobs-{}.txt", process::id()));
        if let Err(error) = fs::write(&path, "3\n250\n4\n") {
            eprintln!("{error}");
            process::exit(1);
        }
        args.push(path.display().to_string());
    }
    match run(&args) {
        Ok(total) => println!("{total} pages accepted"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
