# sltools

A lightweight, general-purpose Rust utility library for common tasks such as reading user input, converting values, validating input, printing text, working with the terminal, and manipulating strings.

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

All conversion functions accept values implementing `AsRef<str>`, such as `String` and `&str`.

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

Returns `Err(())` for unrecognized values.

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

These functions repeatedly ask for input until the user enters a recognized boolean value. They accept the same values as `to_bool()`.

### Pausing

| Function | Description | Return type |
|---|---|---|
| `pause()` | Waits for the user to enter a line. | `()` |
| `pause_msg(msg)` | Displays a prompt, then waits for input. | `()` |

### Terminal

| Function | Description | Return type |
|---|---|---|
| `clear()` | Clears the terminal screen and moves the cursor to the top-left corner. | `()` |

Uses ANSI escape sequences supported by most modern terminals.

### String utilities

All string utility functions accept values implementing `AsRef<str>`.

| Function | Description | Return type |
|---|---|---|
| `capitalize(x)` | Converts the first character to uppercase and keeps the rest unchanged. | `String` |
| `count_words(x)` | Counts whitespace-separated words. | `i32` |
| `turnicate(x, y)` | Returns at most the first `y` Unicode characters. | `String` |
| `reverse_s(x)` | Reverses a string by Unicode characters. | `String` |
| `rm_whitespace(x)` | Removes all whitespace characters. | `String` |
| `is_palindrome(x, y)` | Checks whether a string is a palindrome using the selected mode. | `bool` |

#### Reversing and whitespace

```rust
use sltools::{reverse_s, rm_whitespace};

let reversed = reverse_s("Hello"); // "olleH"
let compact = rm_whitespace("Never odd or even"); // "Neveroddoreven"
```

#### Palindrome checking

`is_palindrome(x, y)` uses a `u8` mode to control the comparison:

| Mode | Behaviour |
|---:|---|
| `0` | Exact comparison; case and whitespace matter. |
| `1` | Ignores letter case. |
| `2` | Ignores whitespace. |
| `3` | Ignores both letter case and whitespace. |

Values outside `0..=3` print an error message and return `false`.

```rust
use sltools::is_palindrome;

assert!(is_palindrome("Level", 1));
assert!(is_palindrome("nurses run", 2));
assert!(is_palindrome("Never odd or even", 3));
assert!(!is_palindrome("Level", 0));
```

Note: `turnicate()` is the function's current name in the library. It counts Unicode scalar values, not bytes, so it can safely handle UTF-8 characters such as `ě` and `č`.

## Complete example

```rust
use sltools::{
    capitalize,
    clear,
    count_words,
    input_bool_msg,
    input_msg,
    input_u32_msg,
    is_palindrome,
    pause_msg,
    reverse_s,
    rm_whitespace,
    turnicate,
};

fn main() {
    clear();

    let name = input_msg("Enter your name: ");
    let age = input_u32_msg("Enter your age: ");
    let confirmed = input_bool_msg("Are you ready? (yes/no): ");

    println!();
    println!("Name: {}", capitalize(&name));
    println!("Age: {age}");
    println!("Ready: {confirmed}");
    println!("Your name has {} word(s).", count_words(&name));
    println!("First 5 characters: {}", turnicate(&name, 5));
    println!("Reversed: {}", reverse_s(&name));
    println!("Without whitespace: {}", rm_whitespace(&name));
    println!("Palindrome: {}", is_palindrome(&name, 3));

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

- Rust (edition 2024)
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