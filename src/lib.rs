use std::io::{self, Write};

pub fn input() -> String {
    let mut x = String::new();
    io::stdin().read_line(&mut x).unwrap();
    x.trim().to_string()
}
pub fn to_u32(x: &str) -> u32 {
    x.parse().unwrap()
}
pub fn to_u64(x: &str) -> u64 {
    x.parse().unwrap()
}
pub fn to_i32(x: &str) -> i32 {
    x.parse().unwrap()
}
pub fn to_i64(x: &str) -> i64 {
    x.parse().unwrap()
}
pub fn to_f32(x: &str) -> f32 {
    x.parse().unwrap()
}
pub fn to_f64(x: &str) -> f64 {
    x.parse().unwrap()
}
pub fn pause(){
    input();
}
pub fn print(x: &str) {
    print!("{}", x);
    io::stdout().flush().unwrap();
}

