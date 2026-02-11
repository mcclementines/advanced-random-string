# advanced-random-string

`advanced-random-string` is a Rust library for generating random strings with customizable character sets. It supports both basic and cryptographically secure random number generators (RNGs).

## Features

- Generate random strings with customizable character sets.
- Use cryptographically secure RNGs for secure string generation.
- Allow users to specify their own RNGs for advanced use cases.
- Predefined character sets for convenience.
- **Builder pattern** for ergonomic, fluent string generation.
- **Batch generation** for producing multiple strings efficiently.
- **Error handling** — returns `Result` instead of panicking on invalid input.

## Installation

Add `advanced-random-string` to your `Cargo.toml`:

```toml
[dependencies]
advanced-random-string = "0.2.0"
```

## Usage

### Generate a Random String

```rust
use advanced_random_string::{charset, random_string};

let s = random_string::generate(10, charset::BASE62).unwrap();
println!("Generated string: {}", s);

// Specify a custom charset
let s = random_string::generate(10, b"MY_CHARSET").unwrap();
println!("Generated string: {}", s);
```

### Generate an Insecure Random String

Uses `SmallRng` — faster but **not** cryptographically secure.

```rust
use advanced_random_string::{charset, random_string};

let s = random_string::generate_insecure(10, charset::BASE62).unwrap();
println!("Generated string: {}", s);
```

### Generate a Cryptographically Secure Random String

Uses `OsRng` — entropy sourced directly from the OS.

```rust
use advanced_random_string::{charset, random_string};

let s = random_string::generate_os_secure(10, charset::BASE62).unwrap();
println!("Generated string: {}", s);
```

### Generate a Random String with a User-Specified RNG

```rust
use rand::SeedableRng;
use rand::rngs::SmallRng;
use advanced_random_string::{charset, random_string};

let mut rng = SmallRng::from_entropy();
let s = random_string::generate_with_rng(10, charset::BASE62, &mut rng).unwrap();
println!("Generated string: {}", s);
```

### Batch Generation

Generate multiple strings at once, reusing a single RNG instance:

```rust
use advanced_random_string::{charset, random_string};

let strings = random_string::generate_batch(5, 10, charset::ALPHANUMERIC).unwrap();
for s in &strings {
    println!("{}", s);
}
```

### Builder API

For a more ergonomic interface, use the builder:

```rust
use advanced_random_string::builder::RandomStringBuilder;
use advanced_random_string::charset;

let s = RandomStringBuilder::new()
    .length(32)
    .charset(charset::HEXADECIMAL)
    .os_secure()
    .build()
    .unwrap();

// Batch generation via builder
let strings = RandomStringBuilder::new()
    .length(12)
    .charset(charset::DIGITS)
    .build_batch(10)
    .unwrap();
```

### Error Handling

All generation functions return `Result<String, GenerateError>`. An empty charset produces an error instead of panicking:

```rust
use advanced_random_string::random_string;

let result = random_string::generate(10, b"");
assert!(result.is_err());
```

## Predefined Character Sets

The library provides predefined character sets for convenience:

- `ALPHANUMERIC` — `A-Z`, `a-z`, `0-9`
- `UPPERCASE` — `A-Z`
- `LOWERCASE` — `a-z`
- `DIGITS` — `0-9`
- `HEXADECIMAL` — `0-9`, `A-F`, `a-f`
- `ALPHABETIC` — `A-Z`, `a-z`
- `BASE62` — `A-Z`, `a-z`, `0-9`
- `BASE64` — `A-Z`, `a-z`, `0-9`, `+`, `/`
- `ASCII_PRINTABLE` — all printable ASCII characters
- `URLSAFE_BASE64` — `A-Z`, `a-z`, `0-9`, `-`, `_`
- `BINARY` — `0`, `1`
- `OCTAL` — `0-7`
- `SYMBOLS` — common punctuation and symbols
- `WHITESPACE` — space, tab, newline, etc.
- `EXTENDED_ASCII` — all 256 byte values

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
