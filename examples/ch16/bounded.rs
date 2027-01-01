// A server that keeps one balance, refuses long lines and stops when told to.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const LIMIT: u64 = 16; // the longest line that is read, newline included

/// Serves one client. Returns `false` when the server should stop.
fn serve(stream: TcpStream, balance: &mut u32) -> std::io::Result<bool> {
    let mut line = String::new();
    let mut reader = BufReader::new(stream);
    (&mut reader).take(LIMIT).read_line(&mut line)?;
    let (reply, go_on) = match line.strip_suffix('\n') {
        None => ("too long".to_string(), true),
        Some("stop") => ("bye".to_string(), false),
        Some(text) => match text.parse::<u32>().ok().and_then(|pages| balance.checked_sub(pages)) {
            Some(left) => {
                *balance = left;
                (format!("ok {left}"), true)
            }
            None => (format!("refused {balance}"), true),
        },
    };
    writeln!(reader.get_mut(), "{reply}")?;
    Ok(go_on)
}

fn ask(address: std::net::SocketAddr, line: &str) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    stream.write_all(line.as_bytes())?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(reply.trim_end().to_string())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let server = thread::spawn(move || -> std::io::Result<u32> {
        let mut balance = 10;
        for stream in listener.incoming() {
            if !serve(stream?, &mut balance)? {
                break;
            }
        }
        Ok(balance)
    });

    // The long one is exactly the limit, with no newline: nothing is left unread.
    for line in ["4\n", "7\n", "four\n", "1111111111111111", "6\n", "stop\n"] {
        println!("{} -> {}", line.trim_end(), ask(address, line)?);
    }
    println!("server stopped with {}", server.join().expect("server thread")?);
    Ok(())
}
