# sltools

A lightweight Rust utility library designed to simplify common operations such as reading user input, converting strings into numbers, printing text, and pausing program execution.

## Installation

Add the following to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Usage

Import the functions you need:

```rust
use sltools::{input, to_i32, print, pause};

fn main() {
    print("Enter a number: ");

    let value = input();
    let number = to_i32(&value);

    print(&format!("Your number is: {}\n", number));

    pause();
}
```

## Functions

### 1. `input() -> String`

Reads a line from standard input and returns it as a `String`.

**How it works:**
- Creates an empty `String`.
- Reads a line from standard input using `io::stdin().read_line()`.
- Removes leading and trailing whitespace using `.trim()`.
- Returns the resulting string.

**Example:**

```rust
let name = input();
```

### 2. `to_u32(x: &str) -> u32`

Converts a string slice into an unsigned 32-bit integer (`u32`).

**Parameter:** `x: &str`

**Returns:** `u32`

**Example:**

```rust
let number = to_u32("123");
```

### 3. `to_u64(x: &str) -> u64`

Converts a string slice into an unsigned 64-bit integer (`u64`).

**Parameter:** `x: &str`

**Returns:** `u64`

**Example:**

```rust
let number = to_u64("123456789");
```

### 4. `to_i32(x: &str) -> i32`

Converts a string slice into a signed 32-bit integer (`i32`). Supports negative numbers.

**Parameter:** `x: &str`

**Returns:** `i32`

**Example:**

```rust
let number = to_i32("-123");
```

### 5. `to_i64(x: &str) -> i64`

Converts a string slice into a signed 64-bit integer (`i64`). Supports negative numbers.

**Parameter:** `x: &str`

**Returns:** `i64`

**Example:**

```rust
let number = to_i64("-123456789");
```

### 6. `to_f32(x: &str) -> f32`

Converts a string slice into a 32-bit floating-point number (`f32`).

**Parameter:** `x: &str`

**Returns:** `f32`

**Example:**

```rust
let number = to_f32("3.14");
```

### 7. `to_f64(x: &str) -> f64`

Converts a string slice into a 64-bit floating-point number (`f64`).

**Parameter:** `x: &str`

**Returns:** `f64`

**Example:**

```rust
let number = to_f64("3.1415926535");
```

### 8. `pause()`

Waits for the user to enter a line of text before continuing program execution.

Internally, it calls `input()` and discards the returned string.

**Example:**

```rust
println!("Press Enter to continue...");
pause();
```

### 9. `print(x: &str)`

Prints text to standard output without automatically adding a newline.

**Parameter:** `x: &str`

**How it works:**
- Prints the supplied string using `print!()`.
- Flushes standard output using `io::stdout().flush()`.

**Example:**

```rust
print("Hello ");
print("World!");
print("\n");
```

You can also use `format!()` to print formatted values:

```rust
let number = 42;
print(&format!("Number: {}", number));
```

## Important Notes

- The conversion functions use `.parse().unwrap()`.
- Invalid input causes the program to panic.
- `u32` and `u64` are unsigned integer types and cannot represent negative numbers.
- `i32` and `i64` are signed integer types and support negative numbers.
- `f32` and `f64` are floating-point types.
- `f64` provides greater precision than `f32`.
- `input()` and `pause()` read from standard input.
- `print()` does not automatically append a newline.

## Requirements

- Rust
- Cargo

## Repository

[GitHub – jenicek2011/sltools](https://github.com/jenicek2011/sltools)

## License

See the repository for licensing information.