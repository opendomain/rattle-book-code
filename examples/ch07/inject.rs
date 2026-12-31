/// Every outside step can be made to fail: step number `fail_at` returns an error.
struct World {
    fail_at: u32,
    step: u32,
    balance: u8,
    printed: u8,
}

#[derive(Debug, Clone, Copy)]
struct Failed(&'static str);

impl World {
    fn attempt(&mut self, name: &'static str) -> Result<(), Failed> {
        self.step += 1;
        if self.step == self.fail_at { Err(Failed(name)) } else { Ok(()) }
    }
    fn charge(&mut self, n: u8) -> Result<(), Failed> {
        self.attempt("charge")?;
        self.balance -= n;
        Ok(())
    }
    fn refund(&mut self, n: u8) -> Result<(), Failed> {
        self.attempt("refund")?;
        self.balance += n;
        Ok(())
    }
    fn print(&mut self, n: u8) -> Result<(), Failed> {
        self.attempt("print")?;
        self.printed += n;
        Ok(())
    }
    fn notify(&mut self) -> Result<(), Failed> {
        self.attempt("notify")
    }
}

fn naive(w: &mut World) -> Result<(), Failed> {
    w.charge(12)?;
    w.print(12)?;
    w.notify()
}

fn compensating(w: &mut World) -> Result<(), Failed> {
    w.charge(12)?;
    if let Err(e) = w.print(12) {
        w.refund(12)?;
        return Err(e);
    }
    let _ = w.notify();          // a missed message must not undo a finished job
    Ok(())
}

fn run(name: &str, job: fn(&mut World) -> Result<(), Failed>) {
    println!("{name}");
    for fail_at in 1..=4 {
        let mut w = World { fail_at, step: 0, balance: 20, printed: 0 };
        let result = job(&mut w);
        let charged = 20 - w.balance;
        let fair = if charged == w.printed { "fair" } else { "UNFAIR" };
        let said = match result {
            Ok(()) => "ok".to_string(),
            Err(Failed(at)) => format!("failed at {at}"),
        };
        println!("    failure at step {fail_at}: {said:18} charged {charged:2}, printed {:2}  {fair}", w.printed);
    }
}

fn main() {
    run("naive", naive);
    run("compensating", compensating);
}
