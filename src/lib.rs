
use std::io::{self, Write};

pub fn input() -> String {
    let mut x = String::new();

    io::stdin()
        .read_line(&mut x)
        .expect("Failed to read input");

    x.trim().to_string()
}

pub fn to_u32(x: &str) -> Result<u32, std::num::ParseIntError> {
    x.parse::<u32>()
}

pub fn to_u64(x: &str) -> Result<u64, std::num::ParseIntError> {
    x.parse::<u64>()
}

pub fn to_i32(x: &str) -> Result<i32, std::num::ParseIntError> {
    x.parse::<i32>()
}

pub fn to_i64(x: &str) -> Result<i64, std::num::ParseIntError> {
    x.parse::<i64>()
}

pub fn to_f32(x: &str) -> Result<f32, std::num::ParseFloatError> {
    x.parse::<f32>()
}

pub fn to_f64(x: &str) -> Result<f64, std::num::ParseFloatError> {
    x.parse::<f64>()
}

pub fn pause() {
    input();
}

pub fn print(x: &str) {
    print!("{}", x);
    io::stdout().flush().expect("Failed to flush output");
}

