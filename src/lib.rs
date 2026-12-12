use std::io::{self, Write};
use std::num::{ParseFloatError, ParseIntError};

// PRINT

pub fn print(x: &str) {
    print!("{}", x);
    io::stdout().flush().expect("Failed to flush output");
}

// INPUT

pub fn input() -> String {
    input_msg("")
}

pub fn input_msg(msg: &str) -> String {
    print(msg);

    let mut x = String::new();

    io::stdin()
        .read_line(&mut x)
        .expect("Failed to read input");

    x.trim().to_string()
}

// CONVERSIONS

pub fn to_u32(x: impl AsRef<str>) -> Result<u32, ParseIntError> {
    x.as_ref().parse::<u32>()
}

pub fn to_u64(x: impl AsRef<str>) -> Result<u64, ParseIntError> {
    x.as_ref().parse::<u64>()
}

pub fn to_i32(x: impl AsRef<str>) -> Result<i32, ParseIntError> {
    x.as_ref().parse::<i32>()
}

pub fn to_i64(x: impl AsRef<str>) -> Result<i64, ParseIntError> {
    x.as_ref().parse::<i64>()
}

pub fn to_f32(x: impl AsRef<str>) -> Result<f32, ParseFloatError> {
    x.as_ref().parse::<f32>()
}

pub fn to_f64(x: impl AsRef<str>) -> Result<f64, ParseFloatError> {
    x.as_ref().parse::<f64>()
}

pub fn to_bool(x: impl AsRef<str>) -> Result<bool, ()> {
    match x.as_ref().trim().to_lowercase().as_str() {
        "true" | "t" | "yes" | "y" | "1" => Ok(true),
        "false" | "f" | "no" | "n" | "0" => Ok(false),
        _ => Err(()),
    }
}

// INPUT U32

pub fn input_u32() -> u32 {
    input_u32_msg("")
}

pub fn input_u32_msg(msg: &str) -> u32 {
    loop {
        let x = input_msg(msg);

        match to_u32(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT U64

pub fn input_u64() -> u64 {
    input_u64_msg("")
}

pub fn input_u64_msg(msg: &str) -> u64 {
    loop {
        let x = input_msg(msg);

        match to_u64(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT I32

pub fn input_i32() -> i32 {
    input_i32_msg("")
}

pub fn input_i32_msg(msg: &str) -> i32 {
    loop {
        let x = input_msg(msg);

        match to_i32(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT I64

pub fn input_i64() -> i64 {
    input_i64_msg("")
}

pub fn input_i64_msg(msg: &str) -> i64 {
    loop {
        let x = input_msg(msg);

        match to_i64(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT F32

pub fn input_f32() -> f32 {
    input_f32_msg("")
}

pub fn input_f32_msg(msg: &str) -> f32 {
    loop {
        let x = input_msg(msg);

        match to_f32(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT F64

pub fn input_f64() -> f64 {
    input_f64_msg("")
}

pub fn input_f64_msg(msg: &str) -> f64 {
    loop {
        let x = input_msg(msg);

        match to_f64(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid number. Try again."),
        }
    }
}

// INPUT BOOL

pub fn input_bool() -> bool {
    input_bool_msg("")
}

pub fn input_bool_msg(msg: &str) -> bool {
    loop {
        let x = input_msg(msg);

        match to_bool(&x) {
            Ok(value) => return value,
            Err(_) => println!("Invalid boolean (enter true or false). Try again."),
        }
    }
}

// PAUSE

pub fn pause() {
    input();
}

pub fn pause_msg(msg: &str) {
    input_msg(msg);
}

// CLEAR

pub fn clear() {
    print!("\x1B[2J\x1B[H");
}
