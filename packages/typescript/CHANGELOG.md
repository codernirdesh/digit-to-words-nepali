## [1.0.3] - 2026-12-14

### Fixed
- **Bounded work for hostile input.** Scientific notation used to be expanded into a full string, so the 11-character input `"1e400000000"` allocated a ~400 MB string, and exponents past the engine's string limit were misreported as `Input must contain only valid digits`. Shifts beyond 64 places are now clamped to an equivalent short form, and integer parts longer than the supported 41 digits skip `BigInt` parsing. Such inputs now fail with `Input exceeds maximum supported value` (or convert to zero, e.g. `"1e-999999999"`) in milliseconds. A 5 MB string of digits is rejected in ~20 ms instead of ~1.5 s. Results for every input within 64 places are unchanged.
- **Exact decimal rounding.** Decimals were rounded with `Math.round(Number("0.xyz") * 100)`, and binary floating point rounded four three-digit fractions down instead of half-up: `.145`, `.285`, `.565` and `.575`. `digitToNepaliWords(1.145)` returned `"एक दशमलव एक चार"` and now returns `"एक दशमलव एक पाँच"`; `2.575` as currency now reads `अन्ठाउन्न` (58) paisa instead of `सन्ताउन्न` (57). Rounding now uses integer arithmetic on the first three decimal digits, which is exactly half-up. All other inputs are unaffected.

### Documentation
- Restore the complete number scale reference, practical usage tips and cross-language package links.
- The README listed the English currency defaults as `Rupees` / `paisa`. The actual defaults are `Dollars` / `cents`, and they are unchanged. The README now shows how to request rupee wording.

### Changed
- The package now lives in `packages/typescript` of a monorepo that also contains a Rust implementation. Word tables are generated from `shared/mappings`, and both implementations run the shared fixtures in `shared/fixtures`. The published files, exports and type declarations are unchanged.

## [1.0.2] - 2026-09-02

### Fixed
- **Individual-digit decimal mode no longer speaks a padding zero.** `digitToNepaliWords(1.5)` returned `"एक दशमलव पाँच शून्य"` ("one point five zero"); it now returns `"एक दशमलव पाँच"`. When digits are read one by one, a zero the caller never wrote should not be spoken. A zero that *was* written is still kept, in either position — `1.05` → `"शून्य पाँच"`, `"1.50"` → `"पाँच शून्य"`. Combined mode is deliberately unaffected: there the decimal is read as a quantity, so `1.5` correctly stays `"पचास"` / 50 paisa. This keys on `individualDecimalDigits`, not `isCurrency`, so it also fixes currency when that flag is forced on. Set `padDecimalDigits: true` to restore the old output.
- Numbers that JavaScript stringifies in exponential notation no longer crash. `digitToNepaliWords(1e21)` previously threw `SyntaxError: Cannot convert 1e+21 to a BigInt`; it now returns `"एक अङ्क"`. The same applies to very small values such as `1e-7`, which correctly round to zero.
- The upper bound is now enforced for English output too. `digitToEnglishWords("1" + "0".repeat(42))` previously returned a bogus scale phrase instead of throwing.
- English output now honours the documented zero-decimal rule: `digitToEnglishWords(123.001)` returns `"one hundred twenty three"` rather than `"one hundred twenty three point zero"`.
- Cached results are copied in and out of `conversionCache`, so mutating a returned `ConversionResult` can no longer corrupt later conversions.
- `ConversionCache.set` no longer evicts an unrelated entry when overwriting a key that is already cached.

### Changed
- The English and Nepali converters now share a single implementation in `BaseConverter`, removing ~200 lines of duplicated conversion, caching, and default-config logic. Behaviour for documented cases is unchanged.
- `MAX_SUPPORTED_INTEGER` is now derived from the scale table rather than hardcoded, so the bound and the table cannot drift apart when a scale is added.
- `VALID_SCALES` is deprecated in favour of the complete `SCALE_VALUES` table, which is now exported from the package root.

### Added
- `padDecimalDigits` config option — restores the pre-existing padded output in individual-digit mode. Ignored in combined mode, where padding is required for correctness.
- **अदन्त सिंघर / adanta singhar (10^39) added to the scale table.** The README already documented this scale but the code stopped at महासिंघर (10^37), which is why the advertised "up to 10^39" ceiling did not line up. The maximum supported value is now `10^41 - 1` (99 अदन्त सिंघर). This is purely additive — every value that converted before produces identical output; numbers that previously threw now convert.
- `englishToUnicodeNumber` — converts ASCII digits to Nepali unicode digits.
- `unicodeToEnglishDigits` — Nepali unicode digits to an ASCII digit string, with no safe-integer limit.
- Package root now also exports `SCALE_VALUES`, `baseScaleMappings`, `BASE_NUMBERS`, `createNumberWordMap`, `LANGUAGE_DEFAULTS`, `MAX_SUPPORTED_INTEGER`, `isValidNumber`, `ConversionCache`, `NepaliConverter`, and `EnglishConverter`.
- Source maps and declaration maps are published alongside `dist`.
- Test suites for the English converter and the utility modules (213 tests, up from 142).

Version 1.0.2 was first prepared on 2025-12-04 by the release workflow, but the release that reached npm, on 2026-09-02, is the one described above.

## [0.1.2] - 2025-09-23

### Added
- **Individual Decimal Digits Feature**: New configuration option `individualDecimalDigits` to control how decimal places are pronounced
  - Default behavior now spells decimal digits individually for non-currency numbers (e.g., "1.33" → "एक दशमलव तीन तीन")
  - Currency mode retains combined decimal pronunciation (e.g., "1.33" → "रुपैयाँ एक पैसा तेत्तिस")
  - Users can override the default behavior using the `individualDecimalDigits` configuration option

### Changed
- **Breaking Change**: Default decimal pronunciation for non-currency numbers now uses individual digits instead of combined numbers
  - Before: `1.33` → "एक दशमलव तेत्तिस" 
  - After: `1.33` → "एक दशमलव तीन तीन"
- Enhanced cache system to support the new configuration parameter
- Updated both English and Nepali converters to support individual decimal digit pronunciation

### Fixed
- Improved decimal handling logic for better consistency across different number formats

## [0.1.1] - 2025-09-23

- Version bump: patch

## [0.1.0] - 2025-09-23

- Version bump: minor

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.9] - 2025-01-20

### Added
- Complete codebase refactoring for enhanced readability, maintainability, and performance
- Comprehensive JSDoc documentation across all modules
- Enhanced error handling and validation
- LRU caching system for performance optimization
- Factory pattern for converter instances
- 46 new real-world Nepali test scenarios covering diverse contexts
- Specific test cases for complex kharab scale numbers (1756000000000)
- Support for numbers up to 10^39 (Adanta Singhar)
- BigInt support for very large numbers
- Currency formatting with customizable options
- Decimal handling with proper rounding
- English and Nepali language output support

### Changed
- Improved code structure and organization
- Enhanced TypeScript type definitions
- Better error messages and validation
- Optimized performance with caching

### Fixed
- Edge cases in number conversion
- Decimal rounding issues
- BigInt handling improvements

## [Previous Versions]

Previous version history can be found in the git commit history.