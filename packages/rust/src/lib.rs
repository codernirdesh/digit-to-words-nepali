//! Convert numbers to words in **Nepali** and **English**, using the South
//! Asian numbering system (hundred, thousand, lakh, crore, arab, …), with
//! currency formatting, exact decimal rounding, and Nepali Unicode digit
//! utilities.
//!
//! - Every integer up to [`MAX_SUPPORTED_INTEGER`] (10⁴¹ − 1) — beyond `u128` —
//!   via exact decimal-string arithmetic.
//! - Zero runtime dependencies, no `unsafe`, no global state: every function is
//!   pure and thread-safe.
//! - Output identical to the
//!   [`digit-to-words-nepali`](https://www.npmjs.com/package/digit-to-words-nepali)
//!   npm package; both are tested against the same shared fixtures.
//!
//! Minimum supported Rust version: **1.85** (edition 2024).
//!
//! # Quick start
//!
//! ```
//! use digit_to_words_nepali::{digit_to_english_words, digit_to_nepali_words, ConverterConfig};
//!
//! let config = ConverterConfig::default();
//! assert_eq!(digit_to_nepali_words("1234", &config)?, "एक हजार दुई सय चौँतिस");
//! assert_eq!(digit_to_english_words(1234, &config)?, "one thousand two hundred thirty four");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Inputs
//!
//! Anything implementing [`Numeric`]: strings, integer primitives and floats.
//! Prefer strings for very large values and for exact decimals.
//!
//! ```
//! use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig, MAX_SUPPORTED_INTEGER};
//!
//! let config = ConverterConfig::default();
//! assert!(digit_to_nepali_words(u128::MAX, &config)?.starts_with("चौँतिस महासिंघर"));
//! assert!(digit_to_nepali_words(MAX_SUPPORTED_INTEGER, &config)?.starts_with("उनान्सय अदन्त सिंघर"));
//! assert_eq!(digit_to_nepali_words("1.5e5", &config)?, "एक लाख पचास हजार");
//! assert_eq!(digit_to_nepali_words("007", &config)?, "सात");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Decimals
//!
//! The fraction is rounded half-up to two places with exact decimal
//! arithmetic. By default digits are read one by one, and only the digits
//! that were written are spoken:
//!
//! ```
//! use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig};
//!
//! let config = ConverterConfig::default();
//! assert_eq!(digit_to_nepali_words("1.5", &config)?, "एक दशमलव पाँच");
//! assert_eq!(digit_to_nepali_words("1.50", &config)?, "एक दशमलव पाँच शून्य");
//! assert_eq!(digit_to_nepali_words("1.567", &config)?, "एक दशमलव पाँच सात");
//! assert_eq!(digit_to_nepali_words("1.999", &config)?, "दुई");
//! assert_eq!(digit_to_nepali_words("0.009", &config)?, "शून्य दशमलव शून्य एक");
//!
//! let combined = ConverterConfig::default().with_individual_decimal_digits(false);
//! assert_eq!(digit_to_nepali_words("1.5", &combined)?, "एक दशमलव पचास");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Currency
//!
//! ```
//! use digit_to_words_nepali::{digit_to_english_words, digit_to_nepali_words, ConverterConfig};
//!
//! let npr = ConverterConfig::default().with_currency_mode(true);
//! assert_eq!(digit_to_nepali_words("1250.75", &npr)?, "रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर");
//!
//! let no_prefix = npr.clone().with_currency("");
//! assert_eq!(digit_to_nepali_words("5", &no_prefix)?, "पाँच");
//!
//! let rupees = ConverterConfig::default()
//!     .with_currency_mode(true)
//!     .with_currency("Rupees")
//!     .with_currency_decimal_suffix("paisa");
//! assert_eq!(digit_to_english_words("99.99", &rupees)?, "Rupees ninety nine paisa ninety nine");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Custom words
//!
//! ```
//! use digit_to_words_nepali::{
//!     digit_to_english_words, ConverterConfig, CustomScales, CustomUnits, Scale, WordMapping,
//! };
//!
//! let config = ConverterConfig::default()
//!     .with_units(CustomUnits::new().with(1, WordMapping::new("a", "एउटा"))?)
//!     .with_scales(CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख")));
//! assert_eq!(digit_to_english_words(100_000, &config)?, "a lac");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Unicode digits
//!
//! ```
//! use digit_to_words_nepali::{
//!     digit_to_nepali_words, english_to_unicode_number, unicode_to_english_digits,
//!     unicode_to_english_number, ConverterConfig,
//! };
//!
//! assert_eq!(english_to_unicode_number("2081")?, "२०८१");
//! assert_eq!(unicode_to_english_number("२०८१")?, 2081);
//!
//! // Nepali digits are not accepted by the converters directly:
//! let ascii = unicode_to_english_digits("१२३४५")?;
//! assert_eq!(digit_to_nepali_words(&ascii, &ConverterConfig::default())?, "बाह्र हजार तीन सय पैँतालीस");
//! # Ok::<(), digit_to_words_nepali::ConversionError>(())
//! ```
//!
//! # Errors
//!
//! Every fallible function returns [`ConversionError`]; nothing panics on
//! bad input.
//!
//! ```
//! use digit_to_words_nepali::{digit_to_nepali_words, ConversionError, ConverterConfig};
//!
//! let config = ConverterConfig::default();
//! assert_eq!(digit_to_nepali_words("abc", &config), Err(ConversionError::InvalidNumber));
//! assert_eq!(digit_to_nepali_words("1e41", &config), Err(ConversionError::OutOfRange));
//! assert_eq!(digit_to_nepali_words(-1, &config), Err(ConversionError::InvalidNumber));
//! assert_eq!(digit_to_nepali_words(f64::NAN, &config), Err(ConversionError::InvalidNumber));
//! ```
//!
//! # Performance
//!
//! A conversion parses the input once, keeps at most 41 integer digits in a
//! fixed array, and builds the output in a single pre-sized `String`. Work and
//! memory are linear in the length of the input text and independent of its
//! exponent, so hostile inputs such as `"1e999999999"` are rejected in
//! constant memory. There is no cache: conversions take well under a
//! microsecond, which is cheaper than hashing a cache key.
//!
//! # Limitations
//!
//! - Negative numbers are rejected, as in the npm package.
//! - Only two decimal places are spoken.
//! - [`unicode_to_english_number`] returns a `u64`; use
//!   [`unicode_to_english_digits`] for longer digit strings.

mod config;
mod converter;
mod decimal;
mod error;
#[rustfmt::skip] // generated by scripts/generate-mappings.mjs
mod mappings;
mod unicode;
mod validation;

pub use config::{
    ConverterConfig, CustomScales, CustomUnits, Language, LanguageDefaults, ParseLanguageError,
    WordMapping,
};
pub use converter::{digit_to_english_words, digit_to_nepali_words};
pub use error::ConversionError;
pub use mappings::{MAX_SUPPORTED_DIGITS, MAX_SUPPORTED_INTEGER, Scale};
pub use unicode::{
    english_to_unicode_number, unicode_to_english_digits, unicode_to_english_number,
};
pub use validation::{Numeric, is_valid_number};

// Compile and run the README's examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
