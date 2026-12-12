# sltools

A lightweight Rust utility library designed to simplify common operations such as reading user input, validating numeric input, converting strings into numbers, printing text, and pausing program execution.

## Installation

Add the following to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Functions

### Printing

| Function | Description | Return type |
|---|---|---|
| `print(x)` | Prints text without a newline and flushes stdout | `()` |

### Reading text

| Function | Description | Return type |
|---|---|---|
| `input()` | Reads a line without displaying a prompt | `String` |
| `input_msg(msg)` | Displays a prompt, then reads a line | `String` |

Both functions remove surrounding whitespace.

### Number conversion

All conversion functions accept both `String` and `&str` through the `AsRef<str>` trait. They return a `Result`, allowing invalid input to be handled.

| Function | Description | Return type |
|---|---|---|
| `to_u32(x)` | Converts to unsigned 32-bit integer | `Result<u32, ParseIntError>` |
| `to_u64(x)` | Converts to unsigned 64-bit integer | `Result<u64, ParseIntError>` |
| `to_i32(x)` | Converts to signed 32-bit integer | `Result<i32, ParseIntError>` |
| `to_i64(x)` | Converts to signed 64-bit integer | `Result<i64, ParseIntError>` |
| `to_f32(x)` | Converts to 32-bit floating-point number | `Result<f32, ParseFloatError>` |
| `to_f64(x)` | Converts to 64-bit floating-point number | `Result<f64, ParseFloatError>` |

Both forms work:

```rust
use sltools::to_u32;

fn main() {
    let a = to_u32("123");

    let text = String::from("456");
    let b = to_u32(text);
}
```

If you want to reuse the String afterwards, pass a reference:

```rust
let text = String::from("456");
let number = to_u32(&text);
println!("{text}");
```

### Validated numeric input

These functions repeatedly ask for input until the user enters a valid number.

| Function | Return type |
|---|---|
| `input_u32()` / `input_u32_msg(msg)` | `u32` |
| `input_u64()` / `input_u64_msg(msg)` | `u64` |
| `input_i32()` / `input_i32_msg(msg)` | `i32` |
| `input_i64()` / `input_i64_msg(msg)` | `i64` |
| `input_f32()` / `input_f32_msg(msg)` | `f32` |
| `input_f64()` / `input_f64_msg(msg)` | `f64` |

The versions without `_msg` display no prompt. The versions with `_msg` display the supplied message.

If parsing fails, the functions print `Invalid number. Try again.` and ask again.

### Pausing

| Function | Description | Return type |
|---|---|---|
| `pause()` | Waits for the user to enter a line | `()` |
| `pause_msg(msg)` | Displays a prompt, then waits for input | `()` |

## Usage

```rust
use sltools::{
    input_msg,
    input_u32,
    input_i32_msg,
    input_f64_msg,
    pause
};

fn main() {
    let name = input_msg("Enter your name: ");
    let age = input_u32();
    let number = input_i32_msg("Enter an integer: ");
    let temperature = input_f64_msg("Enter temperature: ");

    println!("Name: {name}");
    println!("Age: {age}");
    println!("Number: {number}");
    println!("Temperature: {temperature}");

    pause();
}
```

## Handling conversion errors

```rust
use sltools::to_i32;

fn main() {
    match to_i32("123") {
        Ok(value) => println!("Converted number: {value}"),
        Err(error) => println!("Conversion failed: {error}"),
    }
}
```

You can also use other `Result` methods:

```rust
let number = to_i32("abc").unwrap_or(0);
```

This returns `0` if conversion fails.

## Printing

```rust
use sltools::print;

print("Hello ");
print("world!");
```

## Pausing

```rust
use sltools::{pause, pause_msg};

pause();
pause_msg("Press Enter to continue...");
```

## Requirements

- Rust
- Cargo

No external dependencies are required.

## Building

```bash
cargo build
```

## Testing

```bash
cargo test
```

## Repository

[GitHub - jenicek2011/sltools](https://github.com/jenicek2011/sltools)