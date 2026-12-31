use std::io::{self, Write};

/// A connection that takes a few bytes at a time and can die.
struct Flaky { sent: Vec<u8>, per_call: usize, dies_after: usize }

impl Write for Flaky {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.sent.len() >= self.dies_after {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "cable out"));
        }
        let n = buf.len().min(self.per_call).min(self.dies_after - self.sent.len());
        self.sent.extend_from_slice(&buf[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

fn line(per_call: usize, dies_after: usize, all: bool) {
    let mut w = Flaky { sent: Vec::new(), per_call, dies_after };
    let command: &[u8] = b"PRINT 12 PAGES\n";
    let result = if all { w.write_all(command).map(|_| command.len()) } else { w.write(command) };
    let outcome = match result { Ok(n) => format!("Ok({n})"), Err(e) => format!("Err({e})") };
    println!("{:9} {outcome:16} device received {:?}",
             if all { "write_all" } else { "write" }, String::from_utf8_lossy(&w.sent));
}

fn main() {
    line(7, 100, false);
    line(7, 100, true);
    line(7, 8, true);
}
