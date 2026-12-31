
use std::io::{self, Write};
use std::str::FromStr;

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

pub enum Value {
    U32(u32),
    U64(u64),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    Bool(bool),
}

pub fn to(typ: &str, x: impl AsRef<str>) -> Result<Value, String> {
    let x = x.as_ref().trim();

    match typ {
        "u32" => x.parse::<u32>()
            .map(Value::U32)
            .map_err(|e| e.to_string()),

        "u64" => x.parse::<u64>()
            .map(Value::U64)
            .map_err(|e| e.to_string()),

        "i32" => x.parse::<i32>()
            .map(Value::I32)
            .map_err(|e| e.to_string()),

        "i64" => x.parse::<i64>()
            .map(Value::I64)
            .map_err(|e| e.to_string()),

        "f32" => x.parse::<f32>()
            .map(Value::F32)
            .map_err(|e| e.to_string()),

        "f64" => x.parse::<f64>()
            .map(Value::F64)
            .map_err(|e| e.to_string()),

        "bool" => match x.to_lowercase().as_str() {
            "true" | "t" | "yes" | "y" | "1" => Ok(Value::Bool(true)),
            "false" | "f" | "no" | "n" | "0" => Ok(Value::Bool(false)),
            _ => Err("Invalid boolean".to_string()),
        },

        _ => Err(format!("Unknown type: {typ}")),
    }
}

// TYPED INPUT

pub fn input_u32() -> u32 {
    input_u32_msg("")
}

pub fn input_u32_msg(msg: impl AsRef<str>) -> u32 {
    loop {
        if let Ok(Value::U32(value)) = to("u32", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_u64() -> u64 {
    input_u64_msg("")
}

pub fn input_u64_msg(msg: impl AsRef<str>) -> u64 {
    loop {
        if let Ok(Value::U64(value)) = to("u64", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_i32() -> i32 {
    input_i32_msg("")
}

pub fn input_i32_msg(msg: impl AsRef<str>) -> i32 {
    loop {
        if let Ok(Value::I32(value)) = to("i32", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_i64() -> i64 {
    input_i64_msg("")
}

pub fn input_i64_msg(msg: impl AsRef<str>) -> i64 {
    loop {
        if let Ok(Value::I64(value)) = to("i64", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_f32() -> f32 {
    input_f32_msg("")
}

pub fn input_f32_msg(msg: impl AsRef<str>) -> f32 {
    loop {
        if let Ok(Value::F32(value)) = to("f32", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_f64() -> f64 {
    input_f64_msg("")
}

pub fn input_f64_msg(msg: impl AsRef<str>) -> f64 {
    loop {
        if let Ok(Value::F64(value)) = to("f64", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid number. Try again.");
    }
}

pub fn input_bool() -> bool {
    input_bool_msg("")
}

pub fn input_bool_msg(msg: impl AsRef<str>) -> bool {
    loop {
        if let Ok(Value::Bool(value)) = to("bool", input_msg(msg.as_ref())) {
            return value;
        }
        eprintln!("Invalid boolean. Try again.");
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
