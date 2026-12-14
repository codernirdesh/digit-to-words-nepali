# digit-to-words-nepali

[![Rust CI](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/rust-ci.yml)
[![MSRV 1.85](https://img.shields.io/badge/MSRV-1.85-informational.svg)](#minimum-supported-rust-version)
[![crates.io](https://img.shields.io/crates/v/digit-to-words-nepali.svg)](https://crates.io/crates/digit-to-words-nepali)
[![docs.rs](https://docs.rs/digit-to-words-nepali/badge.svg)](https://docs.rs/digit-to-words-nepali)
[![License: BSD-3-Clause](https://img.shields.io/badge/license-BSD--3--Clause-blue.svg)](./LICENSE)

Convert numbers to words in **Nepali** and **English** using the South Asian
numbering system (hundred, thousand, lakh, crore, arab, …), with currency
formatting, exact decimal rounding, and Nepali Unicode digit utilities.

```text
1234          → एक हजार दुई सय चौँतिस
12500000      → one crore twenty five lakh
1250.75 (NPR) → रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर
```

- **Full range:** every integer up to 10⁴¹ − 1 (41 digits), beyond `u128`.
- **Exact:** decimals are rounded with decimal arithmetic, never floating point.
- **Zero dependencies**, no `unsafe`, no global state; every function is pure
  and thread-safe.
- **Identical output** to the npm package
  [`digit-to-words-nepali`](https://www.npmjs.com/package/digit-to-words-nepali).
  Both implementations are checked against the same shared fixtures and a
  differential test.

## Installation

Install from [crates.io](https://crates.io/crates/digit-to-words-nepali):

```sh
cargo add digit-to-words-nepali
```

Or add to `Cargo.toml`:

```toml
[dependencies]
digit-to-words-nepali = "0.1"
```

## Quick start

```rust
use digit_to_words_nepali::{digit_to_english_words, digit_to_nepali_words, ConverterConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ConverterConfig::default();

    let words = digit_to_nepali_words("1234", &config)?;
    assert_eq!(words, "एक हजार दुई सय चौँतिस");

    let words = digit_to_english_words(1234, &config)?;
    assert_eq!(words, "one thousand two hundred thirty four");
    Ok(())
}
```

## Inputs

Both converters accept anything that implements `Numeric`:

| Input | Notes |
| --- | --- |
| `&str`, `String`, `Cow<str>` | Lossless. Full 41-digit range, exact decimals such as `"1.50"`, scientific notation such as `"1.5e5"`, surrounding whitespace, leading zeros. |
| `u8` … `u128`, `usize`, `i8` … `i128`, `isize` | Exact. Negative values are rejected. |
| `f32`, `f64` | Read in their shortest round-trip form, so `1.50_f64` is `1.5`. `NaN`, infinities and negatives are rejected. |

```rust
use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig, MAX_SUPPORTED_INTEGER};

let config = ConverterConfig::default();
assert_eq!(digit_to_nepali_words(100_000_u32, &config)?, "एक लाख");
assert_eq!(digit_to_nepali_words("1.5e5", &config)?, "एक लाख पचास हजार");
assert_eq!(digit_to_nepali_words(" 007 ", &config)?, "सात");

// The largest supported value, 10^41 - 1, as an exact string constant.
let words = digit_to_nepali_words(MAX_SUPPORTED_INTEGER, &config)?;
assert!(words.starts_with("उनान्सय अदन्त सिंघर उनान्सय महासिंघर"));
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

## Decimals

The decimal part is rounded **half-up to two places** using exact decimal
arithmetic. A part that rounds to zero is omitted, and rounding can carry into
the integer. By default the digits are read one by one, and only the digits
that were actually written are spoken:

```rust
use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig};

let config = ConverterConfig::default();
assert_eq!(digit_to_nepali_words("1.5", &config)?, "एक दशमलव पाँच");
assert_eq!(digit_to_nepali_words("1.50", &config)?, "एक दशमलव पाँच शून्य");
assert_eq!(digit_to_nepali_words("1.05", &config)?, "एक दशमलव शून्य पाँच");
assert_eq!(digit_to_nepali_words("1.567", &config)?, "एक दशमलव पाँच सात");
assert_eq!(digit_to_nepali_words("1.999", &config)?, "दुई");
assert_eq!(digit_to_nepali_words("0.009", &config)?, "शून्य दशमलव शून्य एक");

// Read the decimal as a two-digit number instead ("combined" mode).
let combined = ConverterConfig::default().with_individual_decimal_digits(false);
assert_eq!(digit_to_nepali_words("1.5", &combined)?, "एक दशमलव पचास");

// Or speak the padding zero of a one-digit fraction.
let padded = ConverterConfig::default().with_pad_decimal_digits(true);
assert_eq!(digit_to_nepali_words("1.5", &padded)?, "एक दशमलव पाँच शून्य");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

## Currency

Currency mode prefixes the currency word and reads the decimal part as a
quantity of paisa.

```rust
use digit_to_words_nepali::{digit_to_english_words, digit_to_nepali_words, ConverterConfig};

let npr = ConverterConfig::default().with_currency_mode(true);
assert_eq!(digit_to_nepali_words("1250.75", &npr)?, "रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर");
assert_eq!(digit_to_nepali_words("1.5", &npr)?, "रुपैयाँ एक पैसा पचास");

// An empty currency word omits the prefix.
assert_eq!(digit_to_nepali_words("5.25", &npr.clone().with_currency(""))?, "पाँच पैसा पच्चिस");

// English defaults are "Dollars" and "cents"; set rupee wording explicitly.
let rupees = ConverterConfig::default()
    .with_currency_mode(true)
    .with_currency("Rupees")
    .with_currency_decimal_suffix("paisa");
assert_eq!(digit_to_english_words("10.50", &rupees)?, "Rupees ten paisa fifty");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

## Configuration

`ConverterConfig::default()` matches calling the npm functions without
options. Use the `with_*` builders or set the public fields:

| Field | Default | Meaning |
| --- | --- | --- |
| `lang` | the function's language | `Language::Nepali` or `Language::English` words. |
| `is_currency` | `false` | Currency mode. |
| `currency` | `रुपैयाँ` / `Dollars` | Currency word; `Some("")` omits it. |
| `include_decimal` | `true` | Speak the decimal part. |
| `decimal_suffix` | `दशमलव` / `point` | Word before the decimal part. |
| `currency_decimal_suffix` | `पैसा` / `cents` | Same, in currency mode. |
| `individual_decimal_digits` | `!is_currency` | Digit by digit, or as a two-digit number. |
| `pad_decimal_digits` | `false` | Speak the padding zero in digit-by-digit mode. |
| `units` | empty | Custom words for 0–99 (`CustomUnits`). |
| `scales` | empty | Custom scale names (`CustomScales`). |

`digit_to_english_words` always uses the English defaults for `currency` and
the suffixes, even when `lang` selects Nepali words. This mirrors the npm
package.

## Custom words

Custom unit words are keyed by number (0–99). Custom scale names are keyed by
the `Scale` enum, so a key can never be invalid.

```rust
use digit_to_words_nepali::{
    digit_to_english_words, ConverterConfig, CustomScales, CustomUnits, Scale, WordMapping,
};

let config = ConverterConfig::default()
    .with_units(CustomUnits::new().with(1, WordMapping::new("a", "एउटा"))?)
    .with_scales(CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख")));
assert_eq!(digit_to_english_words(100_000, &config)?, "a lac");

// Unit keys above 99 are rejected when inserted.
assert!(CustomUnits::new().with(100, WordMapping::new("x", "y")).is_err());
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

## Unicode digits

```rust
use digit_to_words_nepali::{
    digit_to_nepali_words, english_to_unicode_number, unicode_to_english_digits,
    unicode_to_english_number, ConverterConfig,
};

assert_eq!(english_to_unicode_number(2081)?, "२०८१");
assert_eq!(english_to_unicode_number("007")?, "००७"); // leading zeros kept
assert_eq!(unicode_to_english_number("२०८१")?, 2081_u64);
assert_eq!(unicode_to_english_digits("००१२३")?, "00123");

// The converters take ASCII digits; convert Nepali digits first.
let ascii = unicode_to_english_digits("१२३४५")?;
assert_eq!(digit_to_nepali_words(&ascii, &ConverterConfig::default())?, "बाह्र हजार तीन सय पैँतालीस");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

## Errors

Every fallible function returns `Result<_, ConversionError>`; bad input never
panics. Each error has a stable code shared with the npm package, and its
`Display` text is the npm package's error message.

```rust
use digit_to_words_nepali::{digit_to_nepali_words, ConversionError, ConverterConfig};

let config = ConverterConfig::default();
match digit_to_nepali_words("1e41", &config) {
    Err(ConversionError::OutOfRange) => {}
    other => panic!("unexpected: {other:?}"),
}

let err = digit_to_nepali_words("-5", &config).unwrap_err();
assert_eq!(err, ConversionError::InvalidNumber);
assert_eq!(err.code(), "invalid_number");
assert_eq!(err.to_string(), "Input must contain only valid digits");
```

| Variant | Code | When |
| --- | --- | --- |
| `InvalidNumber` | `invalid_number` | Not a non-negative decimal number. |
| `OutOfRange` | `out_of_range` | Integer part above 10⁴¹ − 1 after rounding. |
| `EmptyInput` | `empty_input` | Empty string given to a Unicode utility. |
| `InvalidNepaliDigits` | `invalid_nepali_digits` | Character outside `०`–`९`. |
| `InvalidAsciiDigits` | `invalid_ascii_digits` | Not ASCII digits (`english_to_unicode_number`). |
| `NumberTooLarge` | `number_too_large` | Nepali digits above `u64::MAX`. |
| `InvalidCustomMapping` | `invalid_custom_mapping` | Custom unit key above 99. |

## API

| Item | Purpose |
| --- | --- |
| `digit_to_nepali_words(num, &config)` | Nepali words (or English with `lang`). |
| `digit_to_english_words(num, &config)` | English words with English defaults. |
| `english_to_unicode_number(num)` | ASCII digits → `०`–`९`. |
| `unicode_to_english_digits(&str)` | `०`–`९` → ASCII digit `String`, any length. |
| `unicode_to_english_number(&str)` | `०`–`९` → `u64`. |
| `is_valid_number(num)` | Syntax check only, without the range check. |
| `MAX_SUPPORTED_INTEGER`, `MAX_SUPPORTED_DIGITS` | `"999…9"` (41 nines) and `41`. |
| `ConverterConfig`, `Language`, `LanguageDefaults` | Options and language defaults. |
| `WordMapping`, `CustomUnits`, `CustomScales`, `Scale` | Custom words and the scale table. |
| `ConversionError`, `Numeric` | Errors and the accepted input types. |

Full API documentation: <https://docs.rs/digit-to-words-nepali>.

## Performance

A conversion parses the input once, keeps at most 41 integer digits in a fixed
array, and writes the result into one pre-sized `String`. Work and memory are
linear in the input's length and independent of its exponent, so hostile
inputs such as `"1e999999999"` are rejected in constant memory. There is no
cache, because a conversion costs less than hashing a cache key would.

`cargo bench` on an Intel Core i5-1235U (Rust 1.100, release build):

| Case | Time |
| --- | --- |
| `"42"` | ~92 ns |
| `"1234567"` (Nepali) | ~133 ns |
| `1_234_567_u64` (English) | ~164 ns |
| `"1250.75"` (currency) | ~191 ns |
| 41-digit maximum (worst case) | ~560 ns |
| `1234.5_f64` | ~555 ns |
| reject `"1e999999999"` | ~47 ns |
| `is_valid_number("1234.56")` | ~26 ns |

## Minimum supported Rust version

Rust **1.85** (the first release with edition 2024), tested in CI. Raising the
MSRV is treated as a minor-version change.

## Known limitations

- Negative numbers are rejected, as in the npm package.
- Only two decimal places are spoken; further digits only affect rounding.
- Floats are read through their shortest round-trip representation; use
  strings for exact decimals such as `"1.50"`.
- `unicode_to_english_number` returns a `u64` (the npm version is limited to
  2⁵³ − 1). Use `unicode_to_english_digits` for longer digit strings.
- Only Nepali and English output is supported.

## Differences from the npm package

The conversion semantics are identical and specified in
[`shared/specification.md`](https://github.com/codernirdesh/digit-to-words-nepali/blob/main/shared/specification.md).
The API differs only where Rust allows a stronger guarantee:

- Errors are `Result` values with an enum, not thrown exceptions.
- Invalid custom unit keys are rejected when inserted into `CustomUnits`, not
  during conversion. Custom scales are keyed by `Scale`, so invalid scale keys
  cannot be expressed.
- `unicode_to_english_number` returns a `u64`.
- There is no result cache and no converter singleton.

## Number Scale Support

Both implementations support non-negative integers up to `10^41 - 1` (41 digits). The complete South Asian number scale is listed below, using the canonical English and Nepali names.

| Power | English | Nepali | Example |
| --- | --- | --- | --- |
| 10^2 | hundred | सय | 100 |
| 10^3 | thousand | हजार | 1,000 |
| 10^5 | lakh | लाख | 1,00,000 |
| 10^7 | crore | करोड | 1,00,00,000 |
| 10^9 | arab | अरब | 1,00,00,00,000 |
| 10^11 | kharab | खरब | 1,00,00,00,00,000 |
| 10^13 | neel | नील | 1,00,00,00,00,00,000 |
| 10^15 | padma | पद्म | 1,00,00,00,00,00,00,000 |
| 10^17 | shankha | शंख | 1,00,00,00,00,00,00,00,000 |
| 10^19 | udpadh | उपाध | 1,00,00,00,00,00,00,00,00,000 |
| 10^21 | ank | अङ्क | 1,00,00,00,00,00,00,00,00,00,000 |
| 10^23 | jald | जल्द | 1,00,00,00,00,00,00,00,00,00,00,000 |
| 10^25 | madh | मध | 1,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^27 | paraardha | परार्ध | 1,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^29 | ant | अन्त | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^31 | maha ant | महाअन्त | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^33 | shishant | शिशान्त | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^35 | singhar | सिंघर | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^37 | maha singhar | महासिंघर | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |
| 10^39 | adanta singhar | अदन्त सिंघर | 1,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,00,000 |

## Tips, tricks and best practices

### 1. Preserve precision with decimal strings

Rust integer primitives have a finite range, even `u128`. Use decimal strings for portable,
lossless input, especially for financial data.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_nepali_words};

let config = ConverterConfig::default();
assert_eq!(digit_to_nepali_words("1e39", &config)?, "एक अदन्त सिंघर");
let maximum = "9".repeat(41);
let words = digit_to_nepali_words(maximum, &config)?;
assert!(words.starts_with("उनान्सय अदन्त सिंघर"));
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

Scientific notation is supported, but passing an already rounded floating-point
value cannot recover precision lost before conversion.

### 2. Control decimal pronunciation and rounding

| Input | Individual digits (default) | Combined digits |
| --- | --- | --- |
| `"1.5"` | एक दशमलव पाँच | एक दशमलव पचास |
| `"1.50"` | एक दशमलव पाँच शून्य | एक दशमलव पचास |
| `"1.05"` | एक दशमलव शून्य पाँच | एक दशमलव पाँच |
| `"1.567"` | एक दशमलव पाँच सात | एक दशमलव सन्ताउन्न |
| `"1.999"` | दुई | दुई |
| `"0.009"` | शून्य दशमलव शून्य एक | शून्य दशमलव एक |

Decimals round half-up to two places. A zero fractional part is omitted.
Strings preserve explicitly written trailing zeros in individual mode.
Combined mode treats the fraction as hundredths, so `1.5` means fifty
hundredths, not five.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_nepali_words};

let padded = ConverterConfig::default().with_pad_decimal_digits(true);
assert_eq!(digit_to_nepali_words("1.5", &padded)?, "एक दशमलव पाँच शून्य");
let combined = ConverterConfig::default().with_individual_decimal_digits(false);
assert_eq!(digit_to_nepali_words("1.33", &combined)?, "एक दशमलव तेत्तिस");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

### 3. Format invoices, cheques and currency amounts

Currency mode defaults to combined decimal pronunciation. Nepali defaults
are रुपैयाँ and पैसा; English defaults are Dollars and cents. Specify
Rupees and paisa explicitly for English-language NPR amounts.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_english_words};

let npr = ConverterConfig::default()
    .with_currency_mode(true)
    .with_currency("Rupees")
    .with_currency_decimal_suffix("paisa");
assert_eq!(digit_to_english_words("10.50", &npr)?, "Rupees ten paisa fifty");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

Use an empty currency word to omit the prefix. Append any required cheque
suffix (such as "only" or "मात्र") in application code. Keep the original
numeric amount for accounting; the words are a presentation format.

### 4. Customize number and scale words

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_english_words, CustomScales, CustomUnits, Scale, WordMapping};

let custom = ConverterConfig::default()
    .with_units(CustomUnits::new().with(1, WordMapping::new("a", "एउटा"))?)
    .with_scales(CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख")));
assert_eq!(digit_to_english_words(100_000, &custom)?, "a lac");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

### 5. Convert Nepali digits without losing precision

Transliteration changes digit characters, not the numbering system.
For long values or identifiers with leading zeros, use the string-returning
helper rather than converting to a numeric type.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_nepali_words, unicode_to_english_digits};

let ascii = unicode_to_english_digits("००१२३")?;
assert_eq!(ascii, "00123");
assert_eq!(digit_to_nepali_words(&ascii, &ConverterConfig::default())?, "एक सय तेइस");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

### 6. Handle negative values in application code

The converters reject negative numbers. If your application needs signed
amounts, convert the magnitude and add a language-appropriate prefix.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_nepali_words};

let amount = -123_i64;
let magnitude = digit_to_nepali_words(amount.unsigned_abs(), &ConverterConfig::default())?;
let words = if amount < 0 { format!("ऋणात्मक {magnitude}") } else { magnitude };
assert_eq!(words, "ऋणात्मक एक सय तेइस");
# Ok::<(), digit_to_words_nepali::ConversionError>(())
```

For exact decimal strings, separate the sign without converting to a float.

### 7. Validate input and handle errors

Reject or normalize formatted input (commas, currency symbols, Nepali digits)
before passing it to the converter. Invalid text, negative numbers, NaN,
infinity and values above the supported range are rejected. Rounding can
also carry a value beyond the maximum.

```rust
use digit_to_words_nepali::{ConverterConfig, digit_to_nepali_words, ConversionError};

match digit_to_nepali_words("1e41", &ConverterConfig::default()) {
    Err(ConversionError::OutOfRange) => { /* show a validation message */ }
    Err(error) => eprintln!("{error}"),
    Ok(words) => println!("{words}"),
}
```

### 8. Migration and compatibility

- For the historical combined non-currency decimal behavior, set
  `individualDecimalDigits: false` (TypeScript) or
  `with_individual_decimal_digits(false)` (Rust).
- To restore spoken padding zeros, use `padDecimalDigits: true` or
  `with_pad_decimal_digits(true)`.
- TypeScript uses exceptions; Rust returns typed `Result` values.
- Both implementations share the same conversion rules, but their APIs and
  numeric input types differ.

Both implementations share the same conversion specification. See the [project README](https://github.com/codernirdesh/digit-to-words-nepali#readme) for cross-language examples.

## License

BSD-3-Clause. See [LICENSE](./LICENSE).
