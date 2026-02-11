//! src/builder.rs
//!
//! A builder pattern API for generating random strings with a fluent interface.

use rand::{
    distributions::Uniform,
    rngs::{OsRng, SmallRng},
    thread_rng, Rng, SeedableRng,
};

use crate::charset;
use crate::random_string::GenerateError;

/// Selects which random number generator to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RngKind {
    /// Thread-local RNG (default). Cryptographically secure and fast.
    ThreadRng,
    /// SmallRng — fast but **not** cryptographically secure.
    Insecure,
    /// OsRng — cryptographically secure, sourced from the OS.
    OsSecure,
}

/// A builder for constructing random strings with a fluent API.
///
/// # Examples
///
/// ```
/// use advanced_random_string::builder::RandomStringBuilder;
/// use advanced_random_string::charset;
///
/// // Simple usage with defaults
/// let s = RandomStringBuilder::new()
///     .length(16)
///     .build()
///     .unwrap();
/// assert_eq!(s.len(), 16);
///
/// // Customized generation
/// let s = RandomStringBuilder::new()
///     .length(32)
///     .charset(charset::HEXADECIMAL)
///     .os_secure()
///     .build()
///     .unwrap();
/// assert_eq!(s.len(), 32);
/// ```
#[derive(Debug, Clone)]
pub struct RandomStringBuilder<'a> {
    length: usize,
    charset: &'a [u8],
    rng_kind: RngKind,
}

impl<'a> Default for RandomStringBuilder<'a> {
    fn default() -> Self {
        Self {
            length: 16,
            charset: charset::ALPHANUMERIC,
            rng_kind: RngKind::ThreadRng,
        }
    }
}

impl<'a> RandomStringBuilder<'a> {
    /// Creates a new builder with default settings:
    /// - length: 16
    /// - charset: [`ALPHANUMERIC`](crate::charset::ALPHANUMERIC)
    /// - RNG: thread-local (cryptographically secure)
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the length of the generated string.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// Sets the character set to use for generation.
    pub fn charset(mut self, charset: &'a [u8]) -> Self {
        self.charset = charset;
        self
    }

    /// Use the thread-local RNG (default). Cryptographically secure.
    pub fn thread_rng(mut self) -> Self {
        self.rng_kind = RngKind::ThreadRng;
        self
    }

    /// Use SmallRng. Faster but **not** cryptographically secure.
    pub fn insecure(mut self) -> Self {
        self.rng_kind = RngKind::Insecure;
        self
    }

    /// Use OsRng. Cryptographically secure, sourced from the OS.
    pub fn os_secure(mut self) -> Self {
        self.rng_kind = RngKind::OsSecure;
        self
    }

    /// Builds and returns the random string.
    ///
    /// Returns [`GenerateError::EmptyCharset`] if the configured charset is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// use advanced_random_string::builder::RandomStringBuilder;
    ///
    /// let s = RandomStringBuilder::new()
    ///     .length(8)
    ///     .build()
    ///     .unwrap();
    /// assert_eq!(s.len(), 8);
    /// ```
    pub fn build(&self) -> Result<String, GenerateError> {
        if self.charset.is_empty() {
            return Err(GenerateError::EmptyCharset);
        }

        let uniform = Uniform::from(0..self.charset.len());
        let charset = self.charset;

        match self.rng_kind {
            RngKind::ThreadRng => {
                let mut rng = thread_rng();
                Ok(gen_string(self.length, charset, &uniform, &mut rng))
            }
            RngKind::Insecure => {
                let mut rng = SmallRng::from_entropy();
                Ok(gen_string(self.length, charset, &uniform, &mut rng))
            }
            RngKind::OsSecure => {
                let mut rng = OsRng;
                Ok(gen_string(self.length, charset, &uniform, &mut rng))
            }
        }
    }

    /// Builds multiple random strings at once.
    ///
    /// # Examples
    ///
    /// ```
    /// use advanced_random_string::builder::RandomStringBuilder;
    /// use advanced_random_string::charset;
    ///
    /// let strings = RandomStringBuilder::new()
    ///     .length(12)
    ///     .charset(charset::DIGITS)
    ///     .build_batch(5)
    ///     .unwrap();
    /// assert_eq!(strings.len(), 5);
    /// ```
    pub fn build_batch(&self, count: usize) -> Result<Vec<String>, GenerateError> {
        if self.charset.is_empty() {
            return Err(GenerateError::EmptyCharset);
        }

        let uniform = Uniform::from(0..self.charset.len());
        let charset = self.charset;

        match self.rng_kind {
            RngKind::ThreadRng => {
                let mut rng = thread_rng();
                Ok(gen_batch(count, self.length, charset, &uniform, &mut rng))
            }
            RngKind::Insecure => {
                let mut rng = SmallRng::from_entropy();
                Ok(gen_batch(count, self.length, charset, &uniform, &mut rng))
            }
            RngKind::OsSecure => {
                let mut rng = OsRng;
                Ok(gen_batch(count, self.length, charset, &uniform, &mut rng))
            }
        }
    }
}

fn gen_string<R: Rng>(length: usize, charset: &[u8], uniform: &Uniform<usize>, rng: &mut R) -> String {
    (0..length)
        .map(|_| {
            let idx = rng.sample(uniform);
            charset[idx] as char
        })
        .collect()
}

fn gen_batch<R: Rng>(
    count: usize,
    length: usize,
    charset: &[u8],
    uniform: &Uniform<usize>,
    rng: &mut R,
) -> Vec<String> {
    (0..count)
        .map(|_| gen_string(length, charset, uniform, rng))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charset;

    #[test]
    fn builder_default_values() {
        let s = RandomStringBuilder::new().build().unwrap();
        assert_eq!(s.len(), 16); // default length
        // default charset is ALPHANUMERIC
        for ch in s.chars() {
            assert!(charset::ALPHANUMERIC.contains(&(ch as u8)));
        }
    }

    #[test]
    fn builder_custom_length() {
        let s = RandomStringBuilder::new().length(100).build().unwrap();
        assert_eq!(s.len(), 100);
    }

    #[test]
    fn builder_zero_length() {
        let s = RandomStringBuilder::new().length(0).build().unwrap();
        assert_eq!(s, "");
    }

    #[test]
    fn builder_custom_charset() {
        let cs = b"XY";
        let s = RandomStringBuilder::new()
            .length(200)
            .charset(cs)
            .build()
            .unwrap();
        for ch in s.chars() {
            assert!(cs.contains(&(ch as u8)));
        }
    }

    #[test]
    fn builder_empty_charset_returns_error() {
        let result = RandomStringBuilder::new().charset(b"").build();
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn builder_insecure_rng() {
        let s = RandomStringBuilder::new()
            .length(20)
            .insecure()
            .build()
            .unwrap();
        assert_eq!(s.len(), 20);
    }

    #[test]
    fn builder_os_secure_rng() {
        let s = RandomStringBuilder::new()
            .length(20)
            .os_secure()
            .build()
            .unwrap();
        assert_eq!(s.len(), 20);
    }

    #[test]
    fn builder_batch() {
        let strings = RandomStringBuilder::new()
            .length(10)
            .charset(charset::DIGITS)
            .build_batch(5)
            .unwrap();
        assert_eq!(strings.len(), 5);
        for s in &strings {
            assert_eq!(s.len(), 10);
            for ch in s.chars() {
                assert!(charset::DIGITS.contains(&(ch as u8)));
            }
        }
    }

    #[test]
    fn builder_batch_zero_count() {
        let strings = RandomStringBuilder::new().build_batch(0).unwrap();
        assert!(strings.is_empty());
    }

    #[test]
    fn builder_batch_empty_charset_returns_error() {
        let result = RandomStringBuilder::new()
            .charset(b"")
            .build_batch(5);
        assert_eq!(result, Err(GenerateError::EmptyCharset));
    }

    #[test]
    fn builder_chaining_overrides() {
        // Last call wins
        let s = RandomStringBuilder::new()
            .length(5)
            .length(10)
            .charset(charset::DIGITS)
            .charset(charset::UPPERCASE)
            .insecure()
            .os_secure()
            .thread_rng()
            .build()
            .unwrap();
        assert_eq!(s.len(), 10);
        for ch in s.chars() {
            assert!(charset::UPPERCASE.contains(&(ch as u8)));
        }
    }
}
