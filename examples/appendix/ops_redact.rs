// A secret that cannot be printed by accident, and a log line that can be searched.
struct Secret(String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("<redacted>") }
}

impl Secret {
    fn matches(&self, offered: &str) -> bool { self.0 == offered }
}

#[derive(Debug)]
struct Login { user: String, password: Secret }

fn log_line(request: u64, event: &str, login: &Login) -> String {
    format!("request={request} event={event} login={login:?}")
}

fn main() {
    let login = Login { user: "ada".into(), password: Secret("hunter2".into()) };
    let ok = login.password.matches("hunter2");
    println!("{}", log_line(41, if ok { "signed_in" } else { "refused" }, &login));
    println!("same request, next step: request=41 event=page_served user={}", login.user);
}

#[test]
fn the_secret_never_reaches_the_log() {
    let login = Login { user: "ada".into(), password: Secret("hunter2".into()) };
    assert!(!log_line(1, "x", &login).contains("hunter2"));
}
