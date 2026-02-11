//! src/generate.rs

use rand::{
    distributions::Uniform,
    rngs::{OsRng, SmallRng},
    thread_rng, Rng, SeedableRng,
};
use std::fmt;

/// Error type for random string generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerateError {
    /// The provided charset was empty.
    EmptyCharset,
}

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerateError::EmptyCharset => write!(f, "charset must not be empty"),
        }
    }
}

impl std::error::Error for GenerateError {}

/// Generates a random string of a specified length using a given character set.
///
/// Uses `thread_rng` which is cryptographically secure and suitable for most use cases.
///
/// # Arguments
///
/// * `length` - The length of the generated string.
/// * `charset` - A slice of bytes representing the character set to use for generating the string.
///
/// # Returns
///
/// A `String` containing randomly selected characters from the provided character set,
/// or a [`GenerateError`] if the charset is empty.
///
/// # Examples
///
/// ```
/// use advanced_random_string::{charset, random_string};
///
/// let random_string = random_string::generate(10, charset::BASE62).unwrap();
/// println!("Generated string: {}", random_string);
///
/// // Specify a custom charset
/// let charset = b"MY_CHARSET";
/// let random_string_with_custom_charset = random_string::generate(10, charset).unwrap();
/// println!("Generated string: {}", random_string_with_custom_charset);
///
/// // Empty charset returns an error
/// assert!(random_string::generate(10, b"").is_err());
/// ```
pub fn generate(length: usize, charset: &[u8]) -> Result<String, GenerateError> {
    let mut rng = thread_rng();

    generate_with_rng(length, charset, &mut rng)
}

/// Generates an insecure random string with SmallRng of a specified length using a given character set.
///
/// Uses `SmallRng` which is faster but **not** cryptographically secure.
/// Suitable for non-security-critical purposes like test data or non-sensitive identifiers.
///
/// # Arguments
///
/// * `length` - The length of the generated string.
/// * `charset` - A slice of bytes representing the character set to use for generating the string.
///
/// # Returns
///
/// A `String` containing randomly selected characters from the provided character set,
/// or a [`GenerateError`] if the charset is empty.
///
/// # Examples
///
/// ```
/// use advanced_random_string::{charset, random_string};
///
/// let random_string = random_string::generate_insecure(10, charset::BASE62).unwrap();
/// println!("Generated string: {}", random_string);
/// ```
pub fn generate_insecure(length: usize, charset: &[u8]) -> Result<String, GenerateError> {
    let mut rng = SmallRng::from_entropy();

    generate_with_rng(length, charset, &mut rng)
}

/// Generates a cryptographically secure random string with OsRng of a specified length using a given character set.
///
/// Uses `OsRng` which sources entropy directly from the operating system.
/// Recommended for security-critical uses such as tokens, passwords, and API keys.
///
/// # Arguments
///
/// * `length` - The length of the generated string.
/// * `charset` - A slice of bytes representing the character set to use for generating the string.
///
/// # Returns
///
/// A `String` containing randomly selected characters from the provided character set,
/// or a [`GenerateError`] if the charset is empty.
///
/// # Examples
///
/// ```
/// use advanced_random_string::{charset, random_string};
///
/// let random_string = random_string::generate_os_secure(10, charset::BASE62).unwrap();
/// println!("Generated string: {}", random_string);
/// ```
pub fn generate_os_secure(length: usize, charset: &[u8]) -> Result<String, GenerateError> {
    let mut rng = OsRng;

    generate_with_rng(length, charset, &mut rng)
}

/// Generates a random string of a specified length using a given character set and RNG.
///
/// This is the most flexible variant, allowing you to pass any RNG that implements [`Rng`].
///
/// # Arguments
///
/// * `length` - The length of the generated string.
/// * `charset` - A slice of bytes representing the character set to use for generating the string.
/// * `rng` - A mutable reference to an RNG implementing the `Rng` trait.
///
/// # Returns
///
/// A `String` containing randomly selected characters from the provided character set,
/// or a [`GenerateError`] if the charset is empty.
///
/// # Examples
///
/// ```
/// use rand::SeedableRng;
/// use rand::rngs::SmallRng;
/// use advanced_random_string::{charset, random_string};
///
/// let mut rng = SmallRng::from_entropy();
/// let random_string = random_string::generate_with_rng(10, charset::BASE62, &mut rng).unwrap();
/// println!("Generated string: {}", random_string);
/// ```
pub fn generate_with_rng<R: Rng>(
    length: usize,
    charset: &[u8],
    rng: &mut R,
) -> Result<String, GenerateError> {
    if charset.is_empty() {
        return Err(GenerateError::EmptyCharset);
    }

    let uniform = Uniform::from(0..charset.len());

    Ok((0..length)
        .map(|_| {
            let idx = rng.sample(uniform);
            charset[idx] as char
        })
        .collect())
}

/// Generates multiple random strings at once, reusing a single RNG instance.
///
/// More efficient than calling [`generate`] in a loop when you need many strings
/// with the same charset and length.
///
/// # Arguments
///
/// * `count` - The number of strings to generate.
/// * `length` - The length of each generated string.
/// * `charset` - A slice of bytes representing the character set to use.
///
/// # Returns
///
/// A `Vec<String>` containing the generated strings,
/// or a [`GenerateError`] if the charset is empty.
///
/// # Examples
///
/// ```
/// use advanced_random_string::{charset, random_string};
///
/// let strings = random_string::generate_batch(5, 10, charset::ALPHANUMERIC).unwrap();
/// assert_eq!(strings.len(), 5);
/// for s in &strings {
///     assert_eq!(s.len(), 10);
/// }
/// ```
pub fn generate_batch(
    count: usize,
    length: usize,
    charset: &[u8],
) -> Result<Vec<String>, GenerateError> {
    if charset.is_empty() {
        return Err(GenerateError::EmptyCharset);
    }

    let mut rng = thread_rng();
    let uniform = Uniform::from(0..charset.len());

    Ok((0..count)
        .map(|_| {
            (0..length)
                .map(|_| {
                    let idx = rng.sample(uniform);
                    charset[idx] as char
                })
                .collect()
        })
        .collect())
}

// Keep the old function name as a deprecated alias for backwards compatibility
#[deprecated(since = "0.2.0", note = "Renamed to `generate_insecure` for correct grammar")]
#[doc(hidden)]
pub fn generate_unsecure(length: usize, charset: &[u8]) -> Result<String, GenerateError> {
    generate_insecure(length, charset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charset;

    // --- Basic generation tests ---

    #[test]
    fn generate_returns_correct_length() {
        for len in [0, 1, 5, 10, 100, 1000] {
            let result = generate(len, charset::ALPHANUMERIC).unwrap();
            assert_eq!(result.len(), len, "Expected length {len}");
        }
    }

    #[test]
    fn generate_zero_length_returns_empty_string() {
        let result = generate(0, charset::BASE62).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn generate_empty_charset_returns_error() {
        let result = generate(10, b"");
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn generate_single_char_charset() {
        let result = generate(20, b"A").unwrap();
        assert_eq!(result, "A".repeat(20));
    }

    #[test]
    fn generate_only_uses_charset_characters() {
        let cs = b"abc";
        let result = generate(1000, cs).unwrap();
        for ch in result.chars() {
            assert!(
                cs.contains(&(ch as u8)),
                "Character '{ch}' not in charset"
            );
        }
    }

    // --- Insecure generation tests ---

    #[test]
    fn generate_insecure_returns_correct_length() {
        let result = generate_insecure(50, charset::DIGITS).unwrap();
        assert_eq!(result.len(), 50);
    }

    #[test]
    fn generate_insecure_empty_charset_returns_error() {
        let result = generate_insecure(10, b"");
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn generate_insecure_only_uses_charset_characters() {
        let result = generate_insecure(500, charset::HEXADECIMAL).unwrap();
        for ch in result.chars() {
            assert!(
                charset::HEXADECIMAL.contains(&(ch as u8)),
                "Character '{ch}' not in HEXADECIMAL charset"
            );
        }
    }

    // --- OS secure generation tests ---

    #[test]
    fn generate_os_secure_returns_correct_length() {
        let result = generate_os_secure(50, charset::UPPERCASE).unwrap();
        assert_eq!(result.len(), 50);
    }

    #[test]
    fn generate_os_secure_empty_charset_returns_error() {
        let result = generate_os_secure(10, b"");
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn generate_os_secure_only_uses_charset_characters() {
        let result = generate_os_secure(500, charset::URLSAFE_BASE64).unwrap();
        for ch in result.chars() {
            assert!(
                charset::URLSAFE_BASE64.contains(&(ch as u8)),
                "Character '{ch}' not in URLSAFE_BASE64 charset"
            );
        }
    }

    // --- Custom RNG tests ---

    #[test]
    fn generate_with_rng_deterministic_output() {
        let mut rng1 = SmallRng::seed_from_u64(42);
        let mut rng2 = SmallRng::seed_from_u64(42);

        let result1 = generate_with_rng(50, charset::ALPHANUMERIC, &mut rng1).unwrap();
        let result2 = generate_with_rng(50, charset::ALPHANUMERIC, &mut rng2).unwrap();

        assert_eq!(result1, result2, "Same seed should produce same output");
    }

    #[test]
    fn generate_with_rng_different_seeds_differ() {
        let mut rng1 = SmallRng::seed_from_u64(1);
        let mut rng2 = SmallRng::seed_from_u64(2);

        let result1 = generate_with_rng(50, charset::ALPHANUMERIC, &mut rng1).unwrap();
        let result2 = generate_with_rng(50, charset::ALPHANUMERIC, &mut rng2).unwrap();

        assert_ne!(result1, result2, "Different seeds should produce different output");
    }

    #[test]
    fn generate_with_rng_empty_charset_returns_error() {
        let mut rng = SmallRng::seed_from_u64(0);
        let result = generate_with_rng(10, b"", &mut rng);
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    // --- Batch generation tests ---

    #[test]
    fn generate_batch_returns_correct_count_and_length() {
        let strings = generate_batch(10, 20, charset::ALPHANUMERIC).unwrap();
        assert_eq!(strings.len(), 10);
        for s in &strings {
            assert_eq!(s.len(), 20);
        }
    }

    #[test]
    fn generate_batch_zero_count_returns_empty_vec() {
        let strings = generate_batch(0, 10, charset::DIGITS).unwrap();
        assert!(strings.is_empty());
    }

    #[test]
    fn generate_batch_empty_charset_returns_error() {
        let result = generate_batch(5, 10, b"");
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn generate_batch_strings_are_distinct() {
        // With ALPHANUMERIC and length 30, collisions are astronomically unlikely
        let strings = generate_batch(100, 30, charset::ALPHANUMERIC).unwrap();
        let unique: std::collections::HashSet<_> = strings.iter().collect();
        assert_eq!(unique.len(), strings.len(), "All generated strings should be unique");
    }

    #[test]
    fn generate_batch_only_uses_charset_characters() {
        let cs = b"XYZ123";
        let strings = generate_batch(20, 50, cs).unwrap();
        for s in &strings {
            for ch in s.chars() {
                assert!(cs.contains(&(ch as u8)), "Character '{ch}' not in charset");
            }
        }
    }

    // --- Charset coverage tests ---

    #[test]
    fn all_predefined_charsets_work() {
        let charsets: &[(&str, &[u8])] = &[
            ("ALPHANUMERIC", charset::ALPHANUMERIC),
            ("UPPERCASE", charset::UPPERCASE),
            ("LOWERCASE", charset::LOWERCASE),
            ("DIGITS", charset::DIGITS),
            ("HEXADECIMAL", charset::HEXADECIMAL),
            ("ALPHABETIC", charset::ALPHABETIC),
            ("BASE62", charset::BASE62),
            ("BASE64", charset::BASE64),
            ("ASCII_PRINTABLE", charset::ASCII_PRINTABLE),
            ("URLSAFE_BASE64", charset::URLSAFE_BASE64),
            ("BINARY", charset::BINARY),
            ("OCTAL", charset::OCTAL),
            ("SYMBOLS", charset::SYMBOLS),
            ("WHITESPACE", charset::WHITESPACE),
            ("EXTENDED_ASCII", charset::EXTENDED_ASCII),
        ];

        for (name, cs) in charsets {
            let result = generate(100, cs);
            assert!(result.is_ok(), "Failed to generate with charset {name}");
            assert_eq!(
                result.unwrap().chars().count(),
                100,
                "Wrong character count with charset {name}"
            );
        }
    }

    // --- Error type tests ---

    #[test]
    fn error_display_message() {
        let err = GenerateError::EmptyCharset;
        assert_eq!(err.to_string(), "charset must not be empty");
    }

    #[test]
    fn error_is_std_error() {
        let err = GenerateError::EmptyCharset;
        let _: &dyn std::error::Error = &err;
    }
}
