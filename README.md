# digit-to-words-nepali

[![TypeScript CI](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/typescript-ci.yml/badge.svg)](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/typescript-ci.yml)
[![Rust CI](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/rust-ci.yml)
[![Parity](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/parity-ci.yml/badge.svg)](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/parity-ci.yml)
[![npm](https://img.shields.io/npm/v/digit-to-words-nepali.svg)](https://www.npmjs.com/package/digit-to-words-nepali)
[![crates.io](https://img.shields.io/crates/v/digit-to-words-nepali.svg)](https://crates.io/crates/digit-to-words-nepali)
[![docs.rs](https://docs.rs/digit-to-words-nepali/badge.svg)](https://docs.rs/digit-to-words-nepali)
[![License: BSD-3-Clause](https://img.shields.io/badge/license-BSD--3--Clause-blue.svg)](./LICENSE)

Convert numbers to words in **Nepali** and **English** using the South Asian
numbering system (hundred, thousand, lakh, crore, arab, …), with currency
formatting, exact decimal rounding, and Nepali Unicode digit utilities. One
specification, several native implementations, identical output.

```text
1234                  → एक हजार दुई सय चौँतिस
                      → one thousand two hundred thirty four
1.05                  → एक दशमलव शून्य पाँच
1250.75 (currency)    → रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर
10^41 − 1             → उनान्सय अदन्त सिंघर उनान्सय महासिंघर … नौ सय उनान्सय
```

## Implementations

| Language | Package | Status | Docs |
| --- | --- | --- | --- |
| TypeScript / JavaScript | [`digit-to-words-nepali`](https://www.npmjs.com/package/digit-to-words-nepali) on npm | Published | [packages/typescript](./packages/typescript/README.md) |
| Rust | [`digit-to-words-nepali`](https://crates.io/crates/digit-to-words-nepali) on crates.io | Published | [Guide](./packages/rust/README.md) · [API docs](https://docs.rs/digit-to-words-nepali) |

Each package has no runtime dependencies, is versioned and released
independently, and is tested against the same shared fixtures.

## Features

- Every non-negative integer up to **10⁴¹ − 1** (99 अदन्त सिंघर / adanta
  singhar), using exact arithmetic (`BigInt` in TypeScript, a fixed digit
  buffer in Rust).
- Nepali and English words with the South Asian scales: सय, हजार, लाख, करोड,
  अरब, खरब, … up to अदन्त सिंघर (10³⁹).
- Decimals rounded **half-up to two places** with exact decimal arithmetic,
  read digit by digit (`1.05` → "एक दशमलव शून्य पाँच") or as a number
  (`1.05` → "एक दशमलव पाँच").
- Currency formatting with रुपैयाँ/पैसा by default, or any custom words.
- Custom words for any number 0–99 and any scale.
- String, integer and float inputs, including scientific notation.
- ASCII ↔ Nepali (Devanagari) digit conversion: `2081` ↔ `२०८१`.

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

## Installation

```sh
# TypeScript / JavaScript
npm install digit-to-words-nepali

# Rust
cargo add digit-to-words-nepali
```

Alternatively, add the Rust dependency directly to `Cargo.toml`:

```toml
[dependencies]
digit-to-words-nepali = "0.1"
```

Rust API documentation is available on [docs.rs](https://docs.rs/digit-to-words-nepali).

## Usage

### TypeScript

```ts
import {
  digitToNepaliWords,
  digitToEnglishWords,
  englishToUnicodeNumber,
  unicodeToEnglishNumber,
} from "digit-to-words-nepali";

digitToNepaliWords(1234);                       // "एक हजार दुई सय चौँतिस"
digitToEnglishWords("12500000");                // "one crore twenty five lakh"
digitToNepaliWords("1.567");                    // "एक दशमलव पाँच सात"
digitToNepaliWords(1250.75, { isCurrency: true });
// "रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर"
digitToEnglishWords("10.50", { isCurrency: true, currency: "Rupees", currencyDecimalSuffix: "paisa" });
// "Rupees ten paisa fifty"
englishToUnicodeNumber(2081);                   // "२०८१"
unicodeToEnglishNumber("२०८१");                 // 2081
```

### Rust

```rust
use digit_to_words_nepali::{
    digit_to_english_words, digit_to_nepali_words, english_to_unicode_number, ConverterConfig,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ConverterConfig::default();
    assert_eq!(digit_to_nepali_words("1234", &config)?, "एक हजार दुई सय चौँतिस");
    assert_eq!(digit_to_english_words(12_500_000, &config)?, "one crore twenty five lakh");

    let npr = ConverterConfig::default().with_currency_mode(true);
    assert_eq!(
        digit_to_nepali_words("1250.75", &npr)?,
        "रुपैयाँ एक हजार दुई सय पचास पैसा पचहत्तर"
    );

    assert_eq!(english_to_unicode_number(2081)?, "२०८१");
    Ok(())
}
```

## Supported range and rounding

| | |
| --- | --- |
| Integers | 0 to 10⁴¹ − 1 (`99999999999999999999999999999999999999999`) |
| Negative numbers | Rejected |
| Decimals | Rounded half-up to 2 places; `1.999` → "दुई", `0.009` → "शून्य दशमलव शून्य एक" |
| Scientific notation | `"1.5e5"` → "एक लाख पचास हजार"; the result is exact for any exponent |

The complete rules are in [`shared/specification.md`](./shared/specification.md).

## Tips, tricks and best practices

The examples below assume the imports shown in Usage. Rust snippets are
intended to run inside a function returning `Result`, as in the quick start.

### 1. Preserve precision with strings or BigInt

JavaScript numbers lose integer precision beyond `Number.MAX_SAFE_INTEGER`.
Rust integers also have a finite range. Use decimal strings for portable,
lossless input, especially for financial data.

```ts
digitToNepaliWords("1000000000000000"); // "एक पद्म"
digitToNepaliWords(BigInt("1000000000")); // "एक अरब"
digitToNepaliWords("1" + "0".repeat(39)); // "एक अदन्त सिंघर"
digitToNepaliWords("9".repeat(41)); // maximum supported integer
```

```rust
let config = ConverterConfig::default();
assert_eq!(digit_to_nepali_words("1e39", &config)?, "एक अदन्त सिंघर");
let maximum = "9".repeat(41);
let words = digit_to_nepali_words(maximum, &config)?;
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

```ts
digitToNepaliWords("1.5", { padDecimalDigits: true });
// "एक दशमलव पाँच शून्य"
digitToNepaliWords("1.33", { individualDecimalDigits: false });
// "एक दशमलव तेत्तिस"
```

```rust
let padded = ConverterConfig::default().with_pad_decimal_digits(true);
assert_eq!(digit_to_nepali_words("1.5", &padded)?, "एक दशमलव पाँच शून्य");
let combined = ConverterConfig::default().with_individual_decimal_digits(false);
assert_eq!(digit_to_nepali_words("1.33", &combined)?, "एक दशमलव तेत्तिस");
```

### 3. Format invoices, cheques and currency amounts

Currency mode defaults to combined decimal pronunciation. Nepali defaults
are रुपैयाँ and पैसा; English defaults are Dollars and cents. Specify
Rupees and paisa explicitly for English-language NPR amounts.

```ts
digitToEnglishWords("10.50", {
  isCurrency: true,
  currency: "Rupees",
  currencyDecimalSuffix: "paisa",
}); // "Rupees ten paisa fifty"
```

```rust
let npr = ConverterConfig::default()
    .with_currency_mode(true)
    .with_currency("Rupees")
    .with_currency_decimal_suffix("paisa");
assert_eq!(digit_to_english_words("10.50", &npr)?, "Rupees ten paisa fifty");
```

Use an empty currency word to omit the prefix. Append any required cheque
suffix (such as "only" or "मात्र") in application code. Keep the original
numeric amount for accounting; the words are a presentation format.

### 4. Customize number and scale words

```ts
digitToNepaliWords(1000, {
  units: { 1: { ne: "एउटा", en: "a" } },
  scales: { 1000: { ne: "हज्जार", en: "hazzar" } },
}); // "एउटा हज्जार"
```

```rust
use digit_to_words_nepali::{CustomScales, CustomUnits, Scale, WordMapping};

let custom = ConverterConfig::default()
    .with_units(CustomUnits::new().with(1, WordMapping::new("a", "एउटा"))?)
    .with_scales(CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख")));
assert_eq!(digit_to_english_words(100_000, &custom)?, "a lac");
```

### 5. Convert Nepali digits without losing precision

Transliteration changes digit characters, not the numbering system.
For long values or identifiers with leading zeros, use the string-returning
helper rather than converting to a numeric type.

```ts
import { unicodeToEnglishDigits } from "digit-to-words-nepali";

unicodeToEnglishDigits("००१२३"); // "00123"
digitToNepaliWords(unicodeToEnglishDigits("१२३४"));
```

```rust
use digit_to_words_nepali::unicode_to_english_digits;

let ascii = unicode_to_english_digits("००१२३")?;
assert_eq!(ascii, "00123");
assert_eq!(digit_to_nepali_words(&ascii, &ConverterConfig::default())?, "एक सय तेइस");
```

### 6. Handle negative values in application code

The converters reject negative numbers. If your application needs signed
amounts, convert the magnitude and add a language-appropriate prefix.

```ts
const amount = -123;
const words = (amount < 0 ? "ऋणात्मक " : "") +
  digitToNepaliWords(Math.abs(amount));
// "ऋणात्मक एक सय तेइस"
```

```rust
let amount = -123_i64;
let magnitude = digit_to_nepali_words(amount.unsigned_abs(), &ConverterConfig::default())?;
let words = if amount < 0 { format!("ऋणात्मक {magnitude}") } else { magnitude };
```

For exact decimal strings, separate the sign without converting to a float.

### 7. Validate input and handle errors

Reject or normalize formatted input (commas, currency symbols, Nepali digits)
before passing it to the converter. Invalid text, negative numbers, NaN,
infinity and values above the supported range are rejected. Rounding can
also carry a value beyond the maximum.

```ts
try {
  digitToNepaliWords("1e41");
} catch (error) {
  console.error(error);
}
```

```rust
use digit_to_words_nepali::ConversionError;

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

For full configuration, API reference, performance notes and additional
examples, see the [TypeScript guide](./packages/typescript/README.md) and
[Rust guide](./packages/rust/README.md).

## Repository layout

```text
packages/
  typescript/   npm package (sources, Jest tests, build config, changelog)
  rust/         Rust crate (sources, tests, examples, benches, changelog)
shared/
  mappings/     canonical words, scales, defaults, digits, rules (JSON)
  fixtures/     language-independent conformance cases
  schema/       JSON Schemas for the above
  specification.md
scripts/
  generate-mappings.mjs   JSON → native TypeScript/Rust constants (--check in CI)
  validate-shared.mjs     schema + semantic validation of shared data
  verify-parity.mjs       differential test: TypeScript vs Rust
  verify-packages.mjs     pack each package and use it from a clean project
```

See [ARCHITECTURE.md](./ARCHITECTURE.md) for how the pieces fit together,
including how to add another language.

## Releases

Packages are versioned independently and released from tags:

| Package | Tag | Changelog |
| --- | --- | --- |
| npm | `npm-vX.Y.Z` | [packages/typescript/CHANGELOG.md](./packages/typescript/CHANGELOG.md) |
| crates.io | `rust-vX.Y.Z` | [packages/rust/CHANGELOG.md](./packages/rust/CHANGELOG.md) |

Tags from before the monorepo (`v0.0.7` … `v1.0.3`) refer to the npm package
and are kept for history; they do not trigger any workflow.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](./CONTRIBUTING.md) first. In
short, change words in `shared/mappings`, regenerate, and make both
implementations pass the shared fixtures. Security issues: see
[SECURITY.md](./SECURITY.md).

## License

[BSD-3-Clause](./LICENSE) © Nirdesh Pokharel
