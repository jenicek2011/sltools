# sltools

A lightweight, general-purpose Rust utility library for common tasks such as reading user input, converting values, validating input, printing text, and working with the terminal.

The library currently has no external dependencies.

## Installation

Add this to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Functions

### Output

| Function | Description | Return type |
|---|---|---|
| `print(x)` | Prints text without a newline and flushes stdout. | `()` |

### Text input

| Function | Description | Return type |
|---|---|---|
| `input()` | Reads a line without displaying a prompt. | `String` |
| `input_msg(msg)` | Displays a prompt, then reads a line. | `String` |

Both functions remove leading and trailing whitespace.

### Type conversion

All conversion functions accept both `String` and `&str` through the `AsRef<str>` trait.

| Function | Description | Return type |
|---|---|---|
| `to_u32(x)` | Converts to an unsigned 32-bit integer. | `Result<u32, ParseIntError>` |
| `to_u64(x)` | Converts to an unsigned 64-bit integer. | `Result<u64, ParseIntError>` |
| `to_i32(x)` | Converts to a signed 32-bit integer. | `Result<i32, ParseIntError>` |
| `to_i64(x)` | Converts to a signed 64-bit integer. | `Result<i64, ParseIntError>` |
| `to_f32(x)` | Converts to a 32-bit floating-point number. | `Result<f32, ParseFloatError>` |
| `to_f64(x)` | Converts to a 64-bit floating-point number. | `Result<f64, ParseFloatError>` |
| `to_bool(x)` | Converts common text representations into a boolean. | `Result<bool, ()>` |

#### Boolean conversion

`to_bool()` accepts these values (case-insensitive):

- True: `true`, `t`, `yes`, `y`, `1`
- False: `false`, `f`, `no`, `n`, `0`

Example:

```rust
use sltools::{to_bool, to_u32};

fn main() {
    let number = to_u32("123");
    let boolean = to_bool("yes");

    println!("{number:?}");
    println!("{boolean:?}");
}
```

### Validated numeric input

These functions keep asking until the user enters a valid number.

| Function | Return type |
|---|---|
| `input_u32()` / `input_u32_msg(msg)` | `u32` |
| `input_u64()` / `input_u64_msg(msg)` | `u64` |
| `input_i32()` / `input_i32_msg(msg)` | `i32` |
| `input_i64()` / `input_i64_msg(msg)` | `i64` |
| `input_f32()` / `input_f32_msg(msg)` | `f32` |
| `input_f64()` / `input_f64_msg(msg)` | `f64` |

The versions without `_msg` display no prompt. The versions with `_msg` display the supplied message.

If parsing fails, the library prints an error message and asks again.

### Validated boolean input

| Function | Return type |
|---|---|
| `input_bool()` | `bool` |
| `input_bool_msg(msg)` | `bool` |

These functions repeatedly ask for input until the user enters a recognized boolean value.

### Pausing

| Function | Description | Return type |
|---|---|---|
| `pause()` | Waits for the user to enter a line. | `()` |
| `pause_msg(msg)` | Displays a prompt, then waits for input. | `()` |

### Terminal

| Function | Description | Return type |
|---|---|---|
| `clear()` | Clears the terminal screen and moves the cursor to the top-left corner. | `()` |

Example:

```rust
use sltools::{clear, print};

fn main() {
    clear();
    print("Terminal cleared!");
}
```

Uses ANSI escape sequences supported by most modern terminals.

## Complete example

```rust
use sltools::{
    clear,
    input_bool_msg,
    input_msg,
    input_u32_msg,
    pause_msg,
};

fn main() {
    clear();

    let name = input_msg("Enter your name: ");
    let age = input_u32_msg("Enter your age: ");
    let confirmed = input_bool_msg("Are you ready? (yes/no): ");

    println!();
    println!("Name: {name}");
    println!("Age: {age}");
    println!("Ready: {confirmed}");

    pause_msg("Press Enter to exit...");
}
```

## Error handling

Conversion functions return `Result`, allowing errors to be handled:

```rust
use sltools::to_i32;

fn main() {
    match to_i32("123") {
        Ok(value) => println!("Converted number: {value}"),
        Err(error) => println!("Conversion failed: {error}"),
    }
}
```

You can also use methods such as `unwrap_or()`:

```rust
let number = to_i32("abc").unwrap_or(0);
```

## Requirements

- Rust
- Cargo

No external dependencies are required.

## Building

```bash
git clone https://github.com/jenicek2011/sltools.git
cd sltools
cargo build
```

## Testing

```bash
cargo test
```

## Repository

[GitHub: jenicek2011/sltools](https://github.com/jenicek2011/sltools)