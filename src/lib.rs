use std::io::{self, Write};
use std::num::{ParseFloatError, ParseIntError};

// PRINT

pub fn print(x: impl AsRef<str>) {
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(x.as_ref().as_bytes());
    let _ = stdout.flush();
}

// INPUT

pub fn input() -> String {
    input_msg("")
}

pub fn input_msg(msg: impl AsRef<str>) -> String {
    print(msg);

    let mut x = String::new();
    io::stdin().read_line(&mut x).expect("Failed to read input");

    x.trim().to_string()
}

// CONVERSIONS

pub fn to_u8(x: impl AsRef<str>) -> Result<u8, ParseIntError> {
    x.as_ref().trim().parse::<u8>()
}

pub fn to_u16(x: impl AsRef<str>) -> Result<u16, ParseIntError> {
    x.as_ref().trim().parse::<u16>()
}

pub fn to_u32(x: impl AsRef<str>) -> Result<u32, ParseIntError> {
    x.as_ref().trim().parse::<u32>()
}

pub fn to_u64(x: impl AsRef<str>) -> Result<u64, ParseIntError> {
    x.as_ref().trim().parse::<u64>()
}

pub fn to_u128(x: impl AsRef<str>) -> Result<u128, ParseIntError> {
    x.as_ref().trim().parse::<u128>()
}

pub fn to_i8(x: impl AsRef<str>) -> Result<i8, ParseIntError> {
    x.as_ref().trim().parse::<i8>()
}

pub fn to_i16(x: impl AsRef<str>) -> Result<i16, ParseIntError> {
    x.as_ref().trim().parse::<i16>()
}

pub fn to_i32(x: impl AsRef<str>) -> Result<i32, ParseIntError> {
    x.as_ref().trim().parse::<i32>()
}

pub fn to_i64(x: impl AsRef<str>) -> Result<i64, ParseIntError> {
    x.as_ref().trim().parse::<i64>()
}

pub fn to_i128(x: impl AsRef<str>) -> Result<i128, ParseIntError> {
    x.as_ref().trim().parse::<i128>()
}

pub fn to_f32(x: impl AsRef<str>) -> Result<f32, ParseFloatError> {
    x.as_ref().trim().parse::<f32>()
}

pub fn to_f64(x: impl AsRef<str>) -> Result<f64, ParseFloatError> {
    x.as_ref().trim().parse::<f64>()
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

pub fn input_u32_msg(msg: impl AsRef<str>) -> u32 {
    loop {
        if let Ok(value) = to_u32(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT U64

pub fn input_u64() -> u64 {
    input_u64_msg("")
}

pub fn input_u64_msg(msg: impl AsRef<str>) -> u64 {
    loop {
        if let Ok(value) = to_u64(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT I32

pub fn input_i32() -> i32 {
    input_i32_msg("")
}

pub fn input_i32_msg(msg: impl AsRef<str>) -> i32 {
    loop {
        if let Ok(value) = to_i32(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT I64

pub fn input_i64() -> i64 {
    input_i64_msg("")
}

pub fn input_i64_msg(msg: impl AsRef<str>) -> i64 {
    loop {
        if let Ok(value) = to_i64(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT F32

pub fn input_f32() -> f32 {
    input_f32_msg("")
}

pub fn input_f32_msg(msg: impl AsRef<str>) -> f32 {
    loop {
        if let Ok(value) = to_f32(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT F64

pub fn input_f64() -> f64 {
    input_f64_msg("")
}

pub fn input_f64_msg(msg: impl AsRef<str>) -> f64 {
    loop {
        if let Ok(value) = to_f64(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

// INPUT BOOL

pub fn input_bool() -> bool {
    input_bool_msg("")
}

pub fn input_bool_msg(msg: impl AsRef<str>) -> bool {
    loop {
        if let Ok(value) = to_bool(input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid boolean (enter true or false). Try again.");
    }
}

// PAUSE

pub fn pause() {
    input();
}

pub fn pause_msg(msg: impl AsRef<str>) {
    input_msg(msg);
}

// CLEAR

pub fn clear() {
    print("\x1B[2J\x1B[H");
}

// STRING UTILITIES

pub fn capitalize(x: impl AsRef<str>) -> String {
    let x = x.as_ref();
    let mut chars = x.chars();

    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn count_words(x: impl AsRef<str>) -> usize {
    x.as_ref().split_whitespace().count()
}

pub fn truncate(x: impl AsRef<str>, y: usize) -> String {
    x.as_ref().chars().take(y).collect()
}

pub fn reverse_s(x: impl AsRef<str>) -> String {
    x.as_ref().chars().rev().collect()
}

pub fn rm_whitespace(x: impl AsRef<str>) -> String {
    x.as_ref().chars().filter(|c| !c.is_whitespace()).collect()
}

// PALINDROME

pub fn is_palindrome(x: impl AsRef<str>, y: u8) -> bool {
    let x = x.as_ref();

    match y {
        0 => x == reverse_s(x),
        1 => {
            let x = x.to_lowercase();
            x == reverse_s(&x)
        }
        2 => {
            let x = rm_whitespace(x);
            x == reverse_s(&x)
        }
        3 => {
            let x = rm_whitespace(x.to_lowercase());
            x == reverse_s(&x)
        }
        _ => {
            eprintln!("Invalid mode. Choose 0-3.");
            false
        }
    }
}
