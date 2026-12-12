# digit-to-words-nepali — Conversion Specification

Version 1 · applies to the TypeScript package ≥ 1.0.3 and the Rust crate ≥ 0.1.0

This document is normative. Every implementation in `packages/` must produce
the outputs described here, and must pass the shared fixtures in
`shared/fixtures/`. Canonical data lives in `shared/mappings/`; the text below
explains how that data is used.

The key words MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119.

## 1. Canonical data

| File | Contents |
| --- | --- |
| `mappings/numbers.json` | Words for 0–99 in English (`en`) and Nepali (`ne`). |
| `mappings/scales.json` | The 20 scales from 10² (hundred / सय) to 10³⁹ (adanta singhar / अदन्त सिंघर), ascending. `value` is an exact decimal string. |
| `mappings/languages.json` | Per-language default currency, decimal suffix and currency decimal suffix. |
| `mappings/digits.json` | ASCII digit → Devanagari digit (U+0966–U+096F). |
| `mappings/rules.json` | Maximum supported integer, decimal rounding parameters, error codes and messages. |

Implementations MUST NOT read these files at runtime. They are compiled into
native constants by `scripts/generate-mappings.mjs`, and the generated code is
committed. CI fails if generated code is stale.

Large numbers are always written as strings in canonical data, so no consumer
loses precision when parsing it.

## 2. Inputs

A conversion input is one of:

- **text** — a string such as `"1234"`, `"0012.50"` or `"1.5e3"`;
- **integer** — a native integer (JavaScript `bigint`, Rust `u8`…`u128`, `i8`…`i128`);
- **float** — a native IEEE-754 binary number (JavaScript `number`, Rust `f32`/`f64`).

### 2.1 Floats

A float is converted to text with the fewest significant digits that
round-trip; when two such digit strings are equally close to the exact binary
value, the even one is chosen (ECMAScript `Number::toString`). For example the
double nearest `93960372381843.62` is exactly `…843.625`, and is read as
`…843.62`. Consequently `1.50`
written as a float literal is the value `1.5`; use text to keep a trailing
zero. `-0` is treated as `0`. `NaN`, `±Infinity` and negative values are
`invalid_number`.

### 2.2 Integers

Negative integers are `invalid_number`. Non-negative integers have no decimal
part.

### 2.3 Text

1. Leading and trailing whitespace is removed. Whitespace means the
   ECMAScript `WhiteSpace` and `LineTerminator` sets (this includes U+FEFF
   and excludes U+0085). Interior whitespace is never allowed.
2. If the remainder matches `^[+-]?D+(\.D+)?[eE][+-]?D+$`, where `D` is an
   ASCII digit, it is **scientific notation** (§2.4).
3. Otherwise it MUST match `^D+(\.D+)?$`. A sign, a bare `.`, a leading or
   trailing `.`, more than one `.`, an exponent without a mantissa, or any
   non-ASCII digit (including Devanagari digits) is `invalid_number`.
4. Leading zeros in the integer part are ignored (`"007"` is 7). Every digit
   written after the point counts for §3, including trailing zeros.

### 2.4 Scientific notation

Let the mantissa digits be `I` (before the point) and `F` (after it, possibly
empty), and the exponent `e`. Define `digits = I ‖ F` and
`p = len(I) + e` (the position of the decimal point within `digits`).

- If the sign is `-` the input is `invalid_number`, even for zero. A `+` sign
  is accepted. (Plain text does not accept a sign; scientific notation does.
  This mirrors the original JavaScript behaviour.)
- If `p ≤ 0`: the integer part is `0` and the fraction is `"0"×(−p) ‖ digits`.
- If `p ≥ len(digits)`: the integer part is `digits ‖ "0"×(p − len(digits))`
  and there is **no** fraction (so `1.5e1` is the integer 15, while `1.50e1`
  is `15.0`: the integer 15 with a one-digit fraction that rounds to zero).
- Otherwise the integer part is `digits[0, p)` and the fraction `digits[p, …)`.

The exponent may be arbitrarily long. Implementations MUST NOT materialise an
unbounded expansion: the result depends only on the count of significant integer
digits and on the first three fraction digits, so an input such as
`"1e999999999"` MUST be rejected as `out_of_range` in constant memory, and
`"1e-999999999"` MUST evaluate to zero.

## 3. Decimal rounding

The fraction is rounded to two places, **half-up**, using exact decimal
arithmetic — never binary floating point:

1. Take the first three fraction digits, right-padded with `0`, as an
   integer `t` (0–999).
2. `r = ⌊(t + 5) / 10⌋` (0–100). Because half-up depends only on the third
   digit, this equals exact half-up rounding of the full fraction.
3. If `r = 100`, add one to the integer part and drop the fraction (`1.999` → `2`).
4. Otherwise the decimal value is `r`, and the **written digit count** is
   `min(len(fraction), 2)`.

The range check (§4) is applied after the carry.

## 4. Range

The integer part MUST be ≤ `rules.maxSupportedInteger`
(10⁴¹ − 1, `99999999999999999999999999999999999999999`), otherwise the result
is `out_of_range`. Syntax is validated before range: `"-1e50"` is
`invalid_number`, `"1e50"` is `out_of_range`.

## 5. Integer words

The integer part, as a digit string of at most 41 digits, is split from the
right into:

- the last two digits `u` (0–99),
- the next digit `h` (hundreds, 0–9),
- then successive two-digit groups `g₃, g₅, …, g₃₉` for the scales
  10³, 10⁵, …, 10³⁹.

Words are emitted from the largest group down: for each group `g > 0`,
`word(g)` then `scale(g)`; then if `h > 0`, `word(h)` then `scale(10²)`; then
if `u > 0`, `word(u)`. An integer part of zero is `word(0)`.

`word(n)` is the custom unit word for `n` if one is configured and non-empty,
otherwise the canonical word. `scale(s)` is likewise the custom scale word or
the canonical one.

```text
1234                → एक हजार दुई सय चौँतिस / one thousand two hundred thirty four
100000              → एक लाख / one lakh
1756000000000       → सत्र खरब छपन्न अरब / seventeen kharab fifty six arab
10^41 − 1           → उनान्सय अदन्त सिंघर उनान्सय महासिंघर … उनान्सय
```

## 6. Decimal words

Only applies when `includeDecimal` is true, a fraction exists, and the
rounded value `r` is not zero (a fraction that rounds to zero is omitted
entirely — `0.001` → `शून्य`).

1. Emit the decimal suffix: `currencyDecimalSuffix` in currency mode,
   otherwise `decimalSuffix`.
2. **Individual mode** (`individualDecimalDigits` true): format `r` as two
   digits. If `padDecimalDigits` is false, keep only the first *written digit
   count* digits (§3). Emit `word(d)` for each digit.
   `1.5` → `पाँच`; `"1.50"` → `पाँच शून्य`; `1.05` → `शून्य पाँच`;
   `0.009` → `शून्य एक`.
3. **Combined mode**: emit `word(r)`. `1.5` → `पचास` (fifty hundredths).

When `includeDecimal` is false the fraction is not spoken, but the rounding
carry of §3 still applies (`1.999` → `दुई`).

## 7. Currency

In currency mode (`isCurrency` true) the currency word is emitted first.
An empty currency word omits the prefix.

```text
1.33 (ne, currency)  → रुपैयाँ एक पैसा तेत्तिस
1.5  (ne, currency)  → रुपैयाँ एक पैसा पचास
```

## 8. Configuration and defaults

| Option | Default | Meaning |
| --- | --- | --- |
| `lang` | entry point's language | `ne` or `en` words. |
| `isCurrency` | `false` | Currency mode. |
| `currency` | language default | Currency word; empty omits it. |
| `includeDecimal` | `true` | Speak the decimal part. |
| `decimalSuffix` | language default | Word between integer and decimal. |
| `currencyDecimalSuffix` | language default | Same, in currency mode. |
| `individualDecimalDigits` | `!isCurrency` | Individual or combined decimal mode. |
| `padDecimalDigits` | `false` | In individual mode, speak the padding zero of a one-digit fraction. |
| `units` | none | Custom words for 0–99. |
| `scales` | none | Custom words for any scale in `scales.json`. |

Language defaults (`languages.json`):

| | `ne` | `en` |
| --- | --- | --- |
| currency | रुपैयाँ | Dollars |
| decimalSuffix | दशमलव | point |
| currencyDecimalSuffix | पैसा | cents |

The English currency defaults are `Dollars`/`cents` for compatibility with
every published version of the npm package. Pass `currency: "Rupees"`,
`currencyDecimalSuffix: "paisa"` for rupee wording.

**Which language's defaults apply.** There are two entry points:

- *Nepali entry* (`digitToNepaliWords` / `digit_to_nepali_words`): `lang`
  defaults to `ne`; defaults come from the effective `lang`.
- *English entry* (`digitToEnglishWords` / `digit_to_english_words`): `lang`
  defaults to `en`; defaults always come from `en`, even when `lang` is
  `ne`. (`digitToEnglishWords(1.5, { lang: "ne" })` → `एक point पाँच`.)

### 8.1 Custom mappings

- A custom unit key MUST be an integer 0–99; a custom scale key MUST name a
  scale in `scales.json`. Each mapping MUST provide both `en` and `ne`
  strings. Otherwise the result is `invalid_custom_mapping`.
- An empty custom word falls back to the canonical word.
- Custom mappings apply to one call only and MUST NOT affect any other call.
- Implementations SHOULD identify scales by name or exponent, not by binary
  floating-point value.

## 9. Output formatting

Words are joined with single spaces. Empty words are dropped, and any run of
whitespace inside a configured word collapses to one space; the result has no
leading or trailing whitespace. Thus a currency of `" "` behaves like an empty
one, and a custom word `"a  b"` is emitted as `a b`.

## 10. Unicode digit utilities

| Function | Input | Output | Errors |
| --- | --- | --- | --- |
| `englishToUnicodeNumber` | text (trimmed as in §2.3) or non-negative integer | Devanagari digit string, leading zeros preserved | `invalid_ascii_digits` for anything but ASCII digits, including empty text, signs, points, and floats that are not whole numbers below 10²¹ |
| `unicodeToEnglishDigits` | text, **not** trimmed | ASCII digit string, any length, leading zeros preserved | `empty_input`; `invalid_nepali_digits` |
| `unicodeToEnglishNumber` | text, not trimmed | native integer | as above, plus `number_too_large` above the native limit |
| `isValidNumber` | any input | `true` if §2 accepts it (range is **not** checked) | — |

The native limit of `unicodeToEnglishNumber` is implementation-specific:
2⁵³ − 1 in JavaScript (`Number.MAX_SAFE_INTEGER`) and `u64::MAX` in Rust.
Shared fixtures only use values ≤ 2⁵³ − 1.

## 11. Errors

Every failure maps to exactly one code from `rules.json`:

| Code | Message |
| --- | --- |
| `invalid_number` | Input must contain only valid digits |
| `out_of_range` | Input exceeds maximum supported value (10^41 - 1) |
| `empty_input` | Input must be a non-empty string |
| `invalid_nepali_digits` | Input must contain only Nepali digits (०-९) |
| `invalid_ascii_digits` | Input must contain only digits (0-9) |
| `number_too_large` | Number exceeds maximum safe integer value |
| `invalid_custom_mapping` | Invalid custom mapping configuration |

JavaScript throws `Error` with the message. Rust returns
`ConversionError` variants whose `Display` output is the message. Where the
type system makes an error impossible (for example a Rust `WordMapping`
always has both strings), the implementation MAY reject it earlier, such as
when the mapping is constructed.

## 12. Fixture format

Fixture files are JSON objects with a `cases` array (schema:
`schema/fixtures.schema.json`). Each case has:

- `name` — unique, human-readable.
- `function` — `words` (default), `englishToUnicodeNumber`,
  `unicodeToEnglishDigits`, `unicodeToEnglishNumber` or `isValidNumber`.
- `input` — always a JSON string, so no value loses precision.
- `inputType` — `string` (default), `number` (parse as an IEEE-754 double,
  §2.1) or `integer` (parse as a native integer; values fit in 128 bits).
- `config` — options from §8 in camelCase. In fixtures, `units` keys are the
  unit value and **`scales` keys are the scale's exponent** (`"5"` = lakh),
  so the fixture never depends on floating-point keys.
- `expected` — for `words`, an object with `ne` (Nepali entry point) and/or
  `en` (English entry point); for other functions, the value directly.
  Unsigned results of `unicodeToEnglishNumber` are written as strings. An
  expected failure is written `{ "error": "<code>" }`.

## 13. Known historical discrepancies

npm `digit-to-words-nepali` 1.0.2 and earlier differ from this
specification in two places. Both are fixed in 1.0.3:

1. **Floating-point rounding.** Decimals were rounded with
   `Math.round(Number("0.xyz") * 100)`, which rounds `.145`, `.285`, `.565`
   and `.575` down. For example `1.145` gave `एक दशमलव एक चार` instead of
   `एक दशमलव एक पाँच`. Every other three-digit fraction was already correct.
2. **Unbounded exponent expansion.** Scientific notation was expanded into a
   full string, so `"1e400000000"` allocated ~400 MB, and exponents beyond
   the engine's string limit were reported as `invalid_number` instead of
   `out_of_range`.
