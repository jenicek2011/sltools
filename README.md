# sltools

**A general-purpose Rust utility library.**

`sltools` provides useful functions for input, output, type conversions, and string manipulation.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
sltools = "0.2.1"
```

Or install directly from GitHub:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Usage

```rust
use sltools::{input_msg, input_f64_msg, clear};

fn main() {
    clear();

    let name = input_msg("Enter your name: ");
    let number = input_f64_msg("Enter a number: ");

    println!("Hello, {name}!");
    println!("Your number is {number}");
}
```

## Functions

### Input and output

| Function | Description |
|---|---|
| `print(x)` | Prints text without a newline. |
| `input()` | Reads a line from the user. |
| `input_msg(msg)` | Prints a prompt and reads a line. |
| `pause()` | Waits for user input. |
| `pause_msg(msg)` | Prints a message and waits for input. |
| `clear()` | Clears the terminal screen. |

### Type conversions

All conversion functions accept `impl AsRef<str>`, supporting both `String` and `&str`.

| Function | Return type |
|---|---|
| `to_u8(x)` | `Result<u8, ParseIntError>` |
| `to_u16(x)` | `Result<u16, ParseIntError>` |
| `to_u32(x)` | `Result<u32, ParseIntError>` |
| `to_u64(x)` | `Result<u64, ParseIntError>` |
| `to_u128(x)` | `Result<u128, ParseIntError>` |
| `to_i8(x)` | `Result<i8, ParseIntError>` |
| `to_i16(x)` | `Result<i16, ParseIntError>` |
| `to_i32(x)` | `Result<i32, ParseIntError>` |
| `to_i64(x)` | `Result<i64, ParseIntError>` |
| `to_i128(x)` | `Result<i128, ParseIntError>` |
| `to_f32(x)` | `Result<f32, ParseFloatError>` |
| `to_f64(x)` | `Result<f64, ParseFloatError>` |
| `to_bool(x)` | `Result<bool, ()>` |

Example:

```rust
use sltools::to_u32;

fn main() {
    let number_text = String::from("123");

    match to_u32(&number_text) {
        Ok(value) => println!("{value}"),
        Err(_) => println!("Invalid number"),
    }
}
```

`to_bool` accepts these values (case-insensitive):

- True: `true`, `t`, `yes`, `y`, `1`
- False: `false`, `f`, `no`, `n`, `0`

### Typed input

These functions repeat input until a valid value is entered.

| Function | Return type |
|---|---|
| `input_u32()` / `input_u32_msg(msg)` | `u32` |
| `input_u64()` / `input_u64_msg(msg)` | `u64` |
| `input_i32()` / `input_i32_msg(msg)` | `i32` |
| `input_i64()` / `input_i64_msg(msg)` | `i64` |
| `input_f32()` / `input_f32_msg(msg)` | `f32` |
| `input_f64()` / `input_f64_msg(msg)` | `f64` |
| `input_bool()` / `input_bool_msg(msg)` | `bool` |

The `_msg` versions display the supplied prompt.

Example:

```rust
use sltools::{input_u32_msg, input_bool_msg};

fn main() {
    let age = input_u32_msg("Enter your age: ");
    let answer = input_bool_msg("Continue? ");

    println!("Age: {age}");
    println!("Continue: {answer}");
}
```

### String utilities

These functions accept both `String` and `&str`.

| Function | Description |
|---|---|
| `capitalize(x)` | Converts the first character to uppercase. |
| `count_words(x)` | Counts whitespace-separated words (`usize`). |
| `truncate(x, y)` | Returns the first `y` Unicode characters. |
| `reverse_s(x)` | Reverses a string by Unicode characters. |
| `rm_whitespace(x)` | Removes all whitespace characters. |

Example:

```rust
use sltools::{capitalize, count_words, truncate, reverse_s, rm_whitespace};

fn main() {
    println!("{}", capitalize("hello"));
    println!("{}", count_words("Hello world"));
    println!("{}", truncate("Hello world", 5));
    println!("{}", reverse_s("hello"));
    println!("{}", rm_whitespace("a b c"));
}
```

### Palindrome

`is_palindrome(x, mode)` checks whether a string is a palindrome.

| Mode | Behavior |
|---|---|
| `0` | Exact comparison. |
| `1` | Ignores letter case. |
| `2` | Ignores whitespace. |
| `3` | Ignores letter case and whitespace. |

Example:

```rust
use sltools::is_palindrome;

fn main() {
    println!("{}", is_palindrome("level", 0));
    println!("{}", is_palindrome("Level", 1));
    println!("{}", is_palindrome("nurses run", 2));
    println!("{}", is_palindrome("Nurses run", 3));
}
```

Punctuation is not ignored. Modes outside `0`–`3` print an error and return `false`.

## Requirements

- Rust edition 2024
- No external dependencies

## Repository

[GitHub: jenicek2011/sltools](https://github.com/jenicek2011/sltools)

## License

MIT