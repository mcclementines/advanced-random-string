//! # advanced-random-string
//!
//! A library for generating random strings with customizable character sets
//! and multiple RNG options.
//!
//! ## Quick Start
//!
//! ```
//! use advanced_random_string::{charset, random_string};
//!
//! // Generate a random alphanumeric string
//! let s = random_string::generate(16, charset::ALPHANUMERIC).unwrap();
//! ```
//!
//! ## Builder API
//!
//! For a more ergonomic interface, use the builder:
//!
//! ```
//! use advanced_random_string::builder::RandomStringBuilder;
//! use advanced_random_string::charset;
//!
//! let s = RandomStringBuilder::new()
//!     .length(32)
//!     .charset(charset::HEXADECIMAL)
//!     .os_secure()
//!     .build()
//!     .unwrap();
//! ```

pub mod builder;
pub mod charset;
pub mod random_string;
