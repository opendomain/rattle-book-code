// The smallest useful web server, and a client that asks it one question.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn answer(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut request = String::new();
    reader.read_line(&mut request)?; // "GET /jobs HTTP/1.1"
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear(); // read up to the empty line
    }
    let (status, body) = match request.split_whitespace().nth(1) {
        Some("/jobs") => ("200 OK", "2 jobs queued\n"),
        _ => ("404 Not Found", "no such page\n"),
    };
    let length = body.len();
    write!(reader.get_mut(), "HTTP/1.1 {status}\r\nContent-Length: {length}\r\n\r\n{body}")
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?; // port 0: any free port
    let address = listener.local_addr()?;
    let server = thread::spawn(move || -> std::io::Result<()> {
        let (stream, _) = listener.accept()?; // a real server loops here
        answer(stream)
    });

    let mut client = TcpStream::connect(address)?;
    client.write_all(b"GET /jobs HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut reply = String::new();
    client.read_to_string(&mut reply)?;
    println!("{}", reply.lines().next().unwrap_or(""));
    println!("{}", reply.lines().last().unwrap_or(""));
    server.join().expect("server thread")
}
