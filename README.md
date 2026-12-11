# sltools

A small Rust utility library designed to simplify common operations such as reading user input, converting strings into integers and printing text.

## Installation

Add the following to your project's `Cargo.toml`:

```toml
[dependencies]
sltools = { git = "https://github.com/jenicek2011/sltools.git" }
```

## Usage

Import the functions you want to use:

```rust
use sltools::{input, to_u32, print};

fn main() {
    print("Enter first number: ");
    let x = input();

    print("Enter second number: ");
    let y = input();

    let num1 = to_u32(&x);
    let num2 = to_u32(&y);

    print(&format!("Sum: {}", num1 + num2));
}
```

## Functions

### 1. `input() -> String`

Reads user input from the terminal.

**Returns:** `String`

The function:
- Creates a new empty `String`.
- Reads a line from standard input.
- Removes trailing and leading whitespace using `.trim()`.
- Returns the resulting string.

Example:

```rust
let name = input();
```

### 2. `to_u32(x: &str) -> u32`

Converts a string slice into an unsigned 32-bit integer (`u32`).

**Parameter:** `x: &str`

**Returns:** `u32`

Uses `.parse()` to convert the string into a number.

Example:

```rust
let number = to_u32("123");
```

Note: The function panics if the input cannot be converted into a `u32`.

### 3. `print(x: &str)`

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

You can also use `format!()` to print formatted values:

```rust
let number = 42;
print(&format!("Number: {}", number));
```

## Requirements

- Rust
- Cargo

## Repository

GitHub: https://github.com/jenicek2011/sltools

## License

See the repository for licensing information.