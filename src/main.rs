use ferris_says::say;
use std::io::{BufWriter, Stdout, stdout};

fn main() {
    let stdout: Stdout = stdout();
    let message: String = String::from("Hello, Rust!");
    let width: usize = message.chars().count();

    let mut writer = BufWriter::new(stdout.lock());
    say(&message, width, &mut writer).unwrap();
}