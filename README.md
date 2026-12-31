# sltools

**A general-purpose Rust utility library.**

`sltools` provides simple utilities for terminal input/output, type conversion, and string manipulation.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
sltools = "0.2.1"
```

Or use the GitHub repository directly:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Quick start

```rust
use sltools::{clear, input_msg, input_f64_msg};

fn main() {
    clear();

    let name = input_msg("Enter your name: ");
    let number = input_f64_msg("Enter a number: ");

    println!("Hello, {name}!");
    println!("Your number is {number}");
}
```

## Type conversion

The `to(type, value)` function converts text into one of the supported types. It returns a `Result<Value, String>`, so conversion errors can be handled without panicking.

| Type name | Value variant | Rust type |
|---|---|---|
| `"u32"` | `Value::U32(value)` | `u32` |
| `"u64"` | `Value::U64(value)` | `u64` |
| `"i32"` | `Value::I32(value)` | `i32` |
| `"i64"` | `Value::I64(value)` | `i64` |
| `"f32"` | `Value::F32(value)` | `f32` |
| `"f64"` | `Value::F64(value)` | `f64` |
| `"bool"` | `Value::Bool(value)` | `bool` |

### Example

```rust
use sltools::{to, Value};

fn main() {
    match to("u32", "23") {
        Ok(Value::U32(number)) => println!("Number: {number}"),
        Ok(_) => println!("Unexpected value type"),
        Err(error) => println!("Conversion failed: {error}"),
    }
}
```

The input value accepts both `String` and `&str`:

```rust
let text = String::from("42");
let result = to("u32", text);
```

### Boolean conversion

Boolean conversion is case-insensitive and accepts:

- True: `true`, `t`, `yes`, `y`, `1`
- False: `false`, `f`, `no`, `n`, `0`

Unknown type names and invalid values return an error.

## Terminal input and output

| Function | Description |
|---|---|
| `print(x)` | Prints text without adding a newline. |
| `input()` | Reads a line and returns it as a `String`. |
| `input_msg(msg)` | Prints a prompt, then reads a line. |
| `pause()` | Waits for a line of input. |
| `pause_msg(msg)` | Prints a message, then waits for input. |
| `clear()` | Sends the terminal clear-screen escape sequence. |

The input functions remove leading and trailing whitespace from the returned text.

## Typed input

Typed input functions keep asking until the entered value can be converted successfully.

| Function | Return type |
|---|---|
| `input_u32()` / `input_u32_msg(msg)` | `u32` |
| `input_u64()` / `input_u64_msg(msg)` | `u64` |
| `input_i32()` / `input_i32_msg(msg)` | `i32` |
| `input_i64()` / `input_i64_msg(msg)` | `i64` |
| `input_f32()` / `input_f32_msg(msg)` | `f32` |
| `input_f64()` / `input_f64_msg(msg)` | `f64` |
| `input_bool()` / `input_bool_msg(msg)` | `bool` |

Example:

```rust
use sltools::{input_bool_msg, input_u32_msg};

fn main() {
    let age = input_u32_msg("Enter a number: ");
    let continue_program = input_bool_msg("Continue? ");

    println!("Value: {age}");
    println!("Continue: {continue_program}");
}
```

## String utilities

These functions accept both `String` and `&str` through `impl AsRef<str>`.

| Function | Description |
|---|---|
| `capitalize(x)` | Converts the first character to uppercase. |
| `count_words(x)` | Counts whitespace-separated words and returns a `usize`. |
| `truncate(x, y)` | Keeps the first `y` Unicode characters. |
| `reverse_s(x)` | Reverses a string by Unicode characters. |
| `rm_whitespace(x)` | Removes all whitespace characters. |

Example:

```rust
use sltools::{capitalize, count_words, reverse_s, rm_whitespace, truncate};

fn main() {
    println!("{}", capitalize("hello"));
    println!("{}", count_words("Hello world"));
    println!("{}", truncate("Hello world", 5));
    println!("{}", reverse_s("hello"));
    println!("{}", rm_whitespace("a b c"));
}
```

## Palindrome

`is_palindrome(x, mode)` checks whether a string reads the same forwards and backwards.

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
    println!("{}", is_palindrome("level", 0));       // true
    println!("{}", is_palindrome("Level", 1));       // true
    println!("{}", is_palindrome("nurses run", 2));  // true
    println!("{}", is_palindrome("Nurses run", 3));  // true
}
```

Punctuation is not ignored. If the mode is outside `0`–`3`, the function prints an error and returns `false`.

## Requirements

- Rust edition 2024
- No external dependencies

## Repository

[GitHub: jenicek2011/sltools](https://github.com/jenicek2011/sltools)

## License

MIT