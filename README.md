# sltools

A small Rust utility library designed to simplify common operations such as reading user input, converting strings into numbers, and printing text.

## Installation

Add the following to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Usage

Import the functions you want to use:

```rust
use sltools::{input, to_u32, to_u64, to_f32, to_f64, print};

fn main() {
    print("Enter a number: ");

    let x = input();
    let number = to_f64(&x);

    print(&format!("Your number is: {}\n", number));
}
```

## Functions

### 1. `input() -> String`

Reads user input from the terminal.

**Returns:** `String`

The function:
- Creates a new empty `String`.
- Reads a line from standard input.
- Removes leading and trailing whitespace using `.trim()`.
- Returns the resulting string.

Example:

```rust
let name = input();
```

### 2. `to_u32(x: &str) -> u32`

Converts a string slice into an unsigned 32-bit integer (`u32`).

**Parameter:** `x: &str`

**Returns:** `u32`

Example:

```rust
let number = to_u32("123");
```

### 3. `to_u64(x: &str) -> u64`

Converts a string slice into an unsigned 64-bit integer (`u64`).

**Parameter:** `x: &str`

**Returns:** `u64`

Example:

```rust
let number = to_u64("123456789");
```

### 4. `to_f32(x: &str) -> f32`

Converts a string slice into a 32-bit floating-point number (`f32`).

**Parameter:** `x: &str`

**Returns:** `f32`

Example:

```rust
let number = to_f32("3.14");
```

### 5. `to_f64(x: &str) -> f64`

Converts a string slice into a 64-bit floating-point number (`f64`).

**Parameter:** `x: &str`

**Returns:** `f64`

Example:

```rust
let number = to_f64("3.1415926535");
```

### 6. `print(x: &str)`

Prints text to the terminal without automatically adding a newline.

**Parameter:** `x: &str`

The function:
- Prints the supplied string.
- Flushes standard output using `io::stdout().flush()`.

Example:

```rust
print("Hello World!");
print("\n");
```

You can also use `format!()`:

```rust
let number = 42;
print(&format!("Number: {}", number));
```

## Important Notes

- The conversion functions use `.parse().unwrap()`.
- Invalid input causes the program to panic.
- `u32` and `u64` are unsigned integers, so they cannot represent negative numbers.
- `f32` and `f64` support floating-point numbers.

## Requirements

- Rust
- Cargo

## Repository

[GitHub: jenicek2011/sltools](https://github.com/jenicek2011/sltools)

## License

See the repository for licensing information.