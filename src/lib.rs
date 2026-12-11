use std::io::{self, Write};

pub fn input() -> String {
    let mut x = String::new();
    io::stdin().read_line(&mut x).unwrap();
    x.trim().to_string()
}

pub fn to_u32(x: &str) -> u32 {
    x.parse().unwrap()
}

pub fn print(x: &str) {
    print!("{}", x);
    io::stdout().flush().unwrap();
}
