// Run the mutation experiment without the tests that were written afterwards.
#[allow(dead_code)]
mod mutate;

fn main() -> std::io::Result<()> {
    let here = std::path::Path::new(file!()).canonicalize()?;
    let root = here.ancestors().nth(3).expect("the repository root");
    mutate::run(&root.join("printshop/rust-app"), true)
}
