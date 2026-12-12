# sltools

A lightweight Rust utility library designed to simplify common operations such as reading user input, converting strings into numbers, printing text, and pausing program execution.

## Installation

Add the following to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Functions

| Function | Description | Return type |
|---|---|---|
| `input()` | Reads user input and removes surrounding whitespace | `String` |
| `to_u32()` | Converts a string into an unsigned 32-bit integer | `Result<u32, ParseIntError>` |
| `to_u64()` | Converts a string into an unsigned 64-bit integer | `Result<u64, ParseIntError>` |
| `to_i32()` | Converts a string into a signed 32-bit integer | `Result<i32, ParseIntError>` |
| `to_i64()` | Converts a string into a signed 64-bit integer | `Result<i64, ParseIntError>` |
| `to_f32()` | Converts a string into a 32-bit floating-point number | `Result<f32, ParseFloatError>` |
| `to_f64()` | Converts a string into a 64-bit floating-point number | `Result<f64, ParseFloatError>` |
| `pause()` | Waits for the user to enter a line | `()` |
| `print()` | Prints text without a newline and flushes stdout | `()` |

## Usage

Import the functions you need:

```rust
use sltools::{input, print, pause, to_i32};

fn main() {
    print("Enter a number: ");

    let x = input();

    match to_i32(&x) {
        Ok(number) => println!("Your number is: {number}"),
        Err(_) => println!("Invalid input!"),
    }

    pause();
}
```

## Number conversion

All conversion functions accept a string (`&str`) and return a `Result`.

Example:

```rust
use sltools::to_i32;

fn main() {
    let number = to_i32("123");

    match number {
        Ok(value) => println!("Converted number: {value}"),
        Err(error) => println!("Conversion failed: {error}"),
    }
}
```

### Error handling

Conversion functions do not panic when the input cannot be converted. Instead, they return an error.

You can handle that error yourself using `match`, `unwrap_or`, or other `Result` methods.

For example:

```rust
let number = to_i32("abc").unwrap_or(0);
```

This returns `0` if conversion fails.

## Input and output

### input()

Reads one line from standard input and returns it as a `String`.

```rust
let name = input();
```

### print()

Prints text without automatically adding a newline.

```rust
print("Hello ");
print("world!");
```

### pause()

Waits for another line of input.

```rust
pause();
```

## Requirements

- Rust
- Cargo

No external dependencies are required.

## Building

To build the library locally:

```bash
cargo build
```

## Testing

```bash
cargo test
```

## Repository

[GitHub - jenicek2011/sltools](https://github.com/jenicek2011/sltools)