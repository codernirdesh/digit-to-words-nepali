# Changelog

All notable changes to the `digit-to-words-nepali` crate are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the crate follows [Semantic Versioning](https://semver.org/). Versions are
independent of the npm package.

## [0.1.1] - 2026-12-14

### Documentation
- Add the complete number scale reference, usage tips, crates.io installation and docs.rs links.

## [0.1.0] - 2026-12-14

First release: a native Rust implementation of the shared specification,
producing the same output as the npm package `digit-to-words-nepali` 1.0.3.

### Added
- `digit_to_nepali_words` and `digit_to_english_words` for every non-negative
  integer up to 10⁴¹ − 1 (`MAX_SUPPORTED_INTEGER`), using exact decimal
  arithmetic rather than `u128`.
- Inputs as strings (including scientific notation), every integer primitive,
  `f32` and `f64` through the sealed `Numeric` trait.
- Half-up rounding of decimals to two places with exact decimal arithmetic,
  individual or combined decimal pronunciation, `pad_decimal_digits`, and
  rounding carries into the integer part.
- Currency formatting with default and custom currency and paisa words.
- Custom unit (`CustomUnits`) and scale (`CustomScales`, keyed by `Scale`) words.
- Unicode digit utilities: `english_to_unicode_number`,
  `unicode_to_english_digits`, `unicode_to_english_number`.
- `is_valid_number`, `ConversionError` with stable error codes, `Language`,
  `LanguageDefaults` and the `Scale` table.
- Zero runtime dependencies, `#![forbid(unsafe_code)]`, MSRV 1.85.
