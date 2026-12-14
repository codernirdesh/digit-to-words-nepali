# digit-to-words-nepali

[![npm](https://img.shields.io/npm/v/digit-to-words-nepali.svg)](https://www.npmjs.com/package/digit-to-words-nepali)
[![TypeScript CI](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/typescript-ci.yml/badge.svg)](https://github.com/codernirdesh/digit-to-words-nepali/actions/workflows/typescript-ci.yml)
[![Rust crate](https://img.shields.io/crates/v/digit-to-words-nepali.svg)](https://crates.io/crates/digit-to-words-nepali)
[![License: BSD-3-Clause](https://img.shields.io/badge/license-BSD--3--Clause-blue.svg)](./LICENSE)

A TypeScript library to convert numbers into their word representations in English and Nepali languages. Supports every non-negative number up to `10^41 - 1` (99 अदन्त सिंघर / adanta singhar) with extensive currency and decimal formatting options.

## Features

- Convert numbers to words in English and Nepali languages
- Support for numbers up to `999...9` (41 nines), effectively `10^41 - 1`. Throws an error for larger numbers or inputs with more than 41 digits (ignoring leading zeros).
- Native BigInt support for large numbers
- High-performance optimizations:
  - LRU caching for frequently converted values
  - Efficient singleton converter instances via factory pattern
  - Binary search algorithm for scale lookup (O(log n) complexity)
- Currency formatting with custom currency names
- Decimal number handling with configurable formats and refined rounding/zero logic
- **Individual decimal digit pronunciation**: Choose between individual digits ("तीन तीन") or combined numbers ("तेत्तिस") for decimal places
- Language-specific defaults
- Accepts `number`, numeric `string`, and `bigint` — including values JavaScript prints in exponential notation (`1e21`)
- Nepali ↔ ASCII digit transliteration helpers
- Zero external dependencies
- Strict input validation
- Fully tested with comprehensive test cases

### Digit transliteration

```typescript
import {
  englishToUnicodeNumber,
  unicodeToEnglishNumber,
  unicodeToEnglishDigits,
} from "digit-to-words-nepali";

englishToUnicodeNumber(2081);        // "२०८१"
unicodeToEnglishNumber("२०८१");      // 2081

// For values beyond Number.MAX_SAFE_INTEGER, keep them as a string:
unicodeToEnglishDigits("९".repeat(30)); // "999999999999999999999999999999"
```

## Installation

```bash
npm install digit-to-words-nepali
```

## Usage Examples

### Basic Usage

```typescript
import { digitToNepaliWords } from "digit-to-words-nepali";

// Simple number conversion
digitToNepaliWords(1234); // "एक हजार दुई सय चौँतिस"

// With English output
digitToNepaliWords(1234, { lang: "en" });
// Output: "one thousand two hundred thirty four"

// Zero
digitToNepaliWords(0);
// Output: "शून्य"
```

### Currency Formatting

```typescript
// Default Nepali currency
digitToNepaliWords(1234.5, {
  isCurrency: true,
  includeDecimal: true,
});
// Output: "रुपैयाँ एक हजार दुई सय चौँतिस पैसा पचास"

// Custom currency in English
digitToNepaliWords(1234.05, {
  lang: "en",
  isCurrency: true,
  includeDecimal: true,
  currency: "dollars",
  currencyDecimalSuffix: "cents"
});
// Output: "dollars one thousand two hundred thirty four cents five"
```

### Large Numbers

```typescript
// Large number (1 Arab)
digitToNepaliWords(BigInt("1000000000"));
// Output: "एक अरब"

// Larger number (12 Kharab 34 Arab 56 Crore 78 Lakh 90 Thousand)
digitToNepaliWords(BigInt("1234567890000"));
// Output: "बाह्र खरब चौँतिस अरब छपन्न करोड अठहत्तर लाख नब्बे हजार"

// Very large number (1 Padma)
digitToNepaliWords(BigInt("1" + "0".repeat(15)));
// Output: "एक पद्म"

// Top of the scale table (10^39)
digitToNepaliWords(BigInt("1" + "0".repeat(39)));
// Output: "एक अदन्त सिंघर"

// Maximum supported number (41 nines)
const maxSupported = BigInt("9".repeat(41));
digitToNepaliWords(maxSupported);
// Output: "उनान्सय अदन्त सिंघर उनान्सय महासिंघर ... नौ सय उनान्सय"

// Numbers larger than 10^41 - 1 will throw an error
try {
  digitToNepaliWords(BigInt("1" + "0".repeat(41))); // 1 followed by 41 zeros
} catch (e) {
  console.error(e.message); // Output: Input exceeds maximum supported value (10^41 - 1)
}

// Complex large number with English output
digitToNepaliWords(BigInt("987654321987654321"), { lang: "en" });
// Output: "nine shankha eighty seven padma sixty five neel forty three
//          kharab twenty one arab ninety eight crore seventy six lakh
//          fifty four thousand three hundred twenty one"

// Complex large number with Nepali output
digitToNepaliWords(BigInt("987654321987654321"));
// Output: "नौ शंख सतासी पद्म पैंसट्ठी नील त्रिचालीस खरब एक्काइस अरब अन्ठान्नब्बे करोड
//          छयहत्तर लाख चवन्न हजार तीन सय एक्काइस"
```

### Working with Negative Numbers
The library focuses on positive number conversion. For negative numbers, use this pattern:

```typescript
// Handle negative numbers in your application logic:
const num = -123;
const prefix = num < 0 ? "ऋणात्मक" : "";
const words = digitToNepaliWords(Math.abs(num));
console.log(`${prefix} ${words}`);
// Output: "ऋणात्मक एक सय तेइस"
```

### Decimal Handling

```typescript
// Individual decimal digits (default for non-currency)
digitToNepaliWords(1255556.33);
// Output: "बाह्र लाख पचपन्न हजार पाँच सय छपन्न दशमलव तीन तीन"

// Currency with combined decimal digits (default for currency)
digitToNepaliWords(1255556.33, { 
  isCurrency: true,
  includeDecimal: true 
});
// Output: "रुपैयाँ बाह्र लाख पचपन्न हजार पाँच सय छपन्न पैसा तेत्तिस"

// Force combined decimal digits for non-currency
digitToNepaliWords(1255556.33, { 
  individualDecimalDigits: false,
  includeDecimal: true 
});
// Output: "बाह्र लाख पचपन्न हजार पाँच सय छपन्न दशमलव तेत्तिस"

// Custom decimal suffix with individual digits
digitToNepaliWords(1.23, {
  lang: "en",
  includeDecimal: true,
  decimalSuffix: "point"
});
// Output: "one point two three"

// Custom decimal suffix with combined digits
digitToNepaliWords(1.23, {
  lang: "en",
  includeDecimal: true,
  individualDecimalDigits: false,
  decimalSuffix: "point"
});
// Output: "one point twenty three"
```

### Decimal Handling Rules

The library follows these rules for decimal places:

1.  **Rounding**: If there are more than 2 decimal places, the number is rounded half-up to 2 decimal places (>= .005 rounds up) using exact decimal arithmetic, so `1.145` is always `1.15`. The examples below use the default individual-digit mode.
    ```typescript
    digitToNepaliWords(1.567, { includeDecimal: true })
    // => "एक दशमलव पाँच सात"  (rounds to 1.57)

    digitToNepaliWords(1.999, { includeDecimal: true })
    // => "दुई"  (rounds to 2.00)

    digitToNepaliWords(0.009, { includeDecimal: true })
    // => "शून्य दशमलव शून्य एक" (rounds to 0.01)

    digitToNepaliWords(0.001, { includeDecimal: true })
    // => "शून्य" (rounds to 0.00)
    ```

2.  **Padding**: Whether a single decimal digit is padded to two depends on how the decimal is being read.

    In **combined** mode the decimal is a *quantity*, so padding is what makes it correct — `1.5` really is fifty hundredths, or 50 paisa:
    ```typescript
    digitToNepaliWords(1.5, { includeDecimal: true, individualDecimalDigits: false })
    // => "एक दशमलव पचास"  (1.50)

    digitToNepaliWords(1.5, { includeDecimal: true, isCurrency: true })
    // => "रुपैयाँ एक पैसा पचास"  (50 paisa)
    ```

    In **individual** mode digits are read one by one, so a zero you never wrote is not spoken:
    ```typescript
    digitToNepaliWords(1.5, { includeDecimal: true })
    // => "एक दशमलव पाँच"

    // A zero you did write is kept, in either position:
    digitToNepaliWords("1.50", { includeDecimal: true }) // => "एक दशमलव पाँच शून्य"
    digitToNepaliWords(1.05, { includeDecimal: true })   // => "एक दशमलव शून्य पाँच"

    // Set padDecimalDigits to restore the padded output:
    digitToNepaliWords(1.5, { includeDecimal: true, padDecimalDigits: true })
    // => "एक दशमलव पाँच शून्य"
    ```

3.  **Zero Decimals**: If the decimal part becomes `00` after rounding, it is omitted from the output unless the integer part is also zero.
    ```typescript
    digitToNepaliWords(1.001, { includeDecimal: true })
    // => "एक" (rounds to 1.00, decimal omitted)

    digitToNepaliWords(0.001, { includeDecimal: true })
    // => "शून्य" (rounds to 0.00, decimal omitted)
    ```

4.  **Currency Format**: These rules apply to both regular and currency formats.
    ```typescript
    digitToNepaliWords(1.567, {
      isCurrency: true,
      includeDecimal: true
    })
    // => "रुपैयाँ एक पैसा सन्ताउन्न"  (rounds to 1.57)

    digitToNepaliWords(1.5, {
      isCurrency: true,
      includeDecimal: true
    })
    // => "रुपैयाँ एक पैसा पचास"  (pads to 1.50)

    digitToNepaliWords(0.009, { isCurrency: true, includeDecimal: true })
    // => "रुपैयाँ शून्य पैसा एक" (rounds to 0.01)
    ```

### Individual vs Combined Decimal Digits

The library now supports two modes for pronouncing decimal digits:

1. **Individual Digits (Default for non-currency)**: Each decimal digit is pronounced separately
   ```typescript
   digitToNepaliWords(1255556.33)
   // => "बाह्र लाख पचपन्न हजार पाँच सय छपन्न दशमलव तीन तीन"
   
   digitToNepaliWords(1.05)
   // => "एक दशमलव शून्य पाँच"
   ```

2. **Combined Digits (Default for currency)**: Decimal digits are treated as a single number
   ```typescript
   digitToNepaliWords(1255556.33, { isCurrency: true })
   // => "रुपैयाँ बाह्र लाख पचपन्न हजार पाँच सय छपन्न पैसा तेत्तिस"
   
   digitToNepaliWords(1.05, { individualDecimalDigits: false })
   // => "एक दशमलव पाँच"
   ```

3. **Override Behavior**: You can control this behavior using the `individualDecimalDigits` option
   ```typescript
   // Force combined digits for non-currency
   digitToNepaliWords(1.33, { individualDecimalDigits: false })
   // => "एक दशमलव तेत्तिस"
   
   // Force individual digits for currency (unusual but possible)
   digitToNepaliWords(1.33, { isCurrency: true, individualDecimalDigits: true })
   // => "रुपैयाँ एक पैसा तीन तीन"
   ```

## Configuration Options

### Basic Configuration
```typescript
interface ConverterConfig {
  lang?: "en" | "ne";           // Output language (default: "ne")
  isCurrency?: boolean;         // Format as currency (default: false)
  includeDecimal?: boolean;     // Include decimal part (default: true)
  individualDecimalDigits?: boolean; // Spell decimal digits individually (default: true for non-currency, false for currency)
  padDecimalDigits?: boolean;   // Pad a single decimal digit to two when spelling individually (default: false; ignored in combined mode)
  currency?: string;            // Custom currency text (empty string omits prefix)
  decimalSuffix?: string;       // Custom decimal suffix (empty string omits suffix)
  currencyDecimalSuffix?: string; // Custom currency decimal suffix (empty string omits suffix)
  units?: Record<number, CustomMapping>;    // Custom number words
  scales?: Record<number, CustomMapping>;   // Custom scale words
}

// CustomMapping type for language-specific text
type CustomMapping = {
  en: string;  // English text
  ne: string;  // Nepali text
};
```

### Custom Mappings Example
```typescript
digitToNepaliWords(1234, {
  units: {
    1: { ne: "एक्का", en: "ekka" },
    2: { ne: "दुक्का", en: "dukka" }
  },
  scales: {
    1000: { ne: "हज्जार", en: "hazzar" }
  }
});
```

### Default Values

#### Nepali (lang: "ne")
```typescript
{
  currency: "रुपैयाँ",
  decimalSuffix: "दशमलव",
  currencyDecimalSuffix: "पैसा"
}
```

#### English (lang: "en")
```typescript
{
  currency: "Dollars",
  decimalSuffix: "point",
  currencyDecimalSuffix: "cents"
}
```

For rupee wording in English, pass `currency: "Rupees"` and `currencyDecimalSuffix: "paisa"`.

## Best Practices

1.  **Migration from v0.1.1 and earlier**: The default decimal behavior changed in v0.1.2. If you need the old combined decimal behavior for non-currency numbers, set `individualDecimalDigits: false`:
    ```typescript
    // Old behavior (v0.1.1 and earlier)
    digitToNepaliWords(1.33) // => "एक दशमलव तेत्तिस"
    
    // New behavior (v0.1.2+)
    digitToNepaliWords(1.33) // => "एक दशमलव तीन तीन"
    
    // To get old behavior in v0.1.2+
    digitToNepaliWords(1.33, { individualDecimalDigits: false })
    // => "एक दशमलव तेत्तिस"
    ```

2.  **Decimal padding in individual-digit mode**: a single decimal digit is no longer padded with a spoken zero. If you depended on the padded output, set `padDecimalDigits: true`:
    ```typescript
    // Old behavior
    digitToNepaliWords(1.5) // => "एक दशमलव पाँच शून्य"

    // New behavior
    digitToNepaliWords(1.5) // => "एक दशमलव पाँच"

    // To get the old behavior back
    digitToNepaliWords(1.5, { padDecimalDigits: true })
    // => "एक दशमलव पाँच शून्य"
    ```
    Combined mode (including the currency default) is unaffected — there the decimal is read as a quantity, so `1.5` stays "पचास" / 50 paisa.

3.  For large numbers (> `Number.MAX_SAFE_INTEGER` or near the 41-digit limit), use `BigInt` strings or `BigInt` literals:
    ```typescript
    digitToNepaliWords(BigInt("12345678901234567890")); // Use BigInt
    digitToNepaliWords("9".repeat(41)); // Use string for max value
    ```

4.  Handle potential errors, especially for invalid inputs or numbers exceeding the maximum supported value:
    ```typescript
    try {
      // These will throw errors
      digitToNepaliWords(-123);        // Negative numbers
      digitToNepaliWords("abc");       // Non-numeric input
      digitToNepaliWords("1.2a");      // Invalid decimal
      digitToNepaliWords(NaN);         // NaN
      digitToNepaliWords(Infinity);    // Infinity
      digitToNepaliWords("1".repeat(42)); // Exceeds max length/value
    } catch (error) {
      console.error(error.message);
    }
    ```

5.  For currency values, typically set both flags:
    ```typescript
    digitToNepaliWords(amount, {
      isCurrency: true,
      includeDecimal: true, // Usually desired for currency
    });
    ```

6.  The library accepts `number`, numeric `string`, and `bigint`. Values JavaScript prints in exponential notation (`1e21`) are expanded before parsing, so they convert correctly.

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


### 5. Convert Nepali digits without losing precision

Transliteration changes digit characters, not the numbering system.
For long values or identifiers with leading zeros, use the string-returning
helper rather than converting to a numeric type.

```ts
import { unicodeToEnglishDigits } from "digit-to-words-nepali";

unicodeToEnglishDigits("००१२३"); // "00123"
digitToNepaliWords(unicodeToEnglishDigits("१२३४"));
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

BSD 3-Clause License - see LICENSE file for details.

## Contributing

Contributions welcome! This package lives in the `packages/typescript` folder of the [digit-to-words-nepali monorepo](https://github.com/codernirdesh/digit-to-words-nepali), alongside a Rust implementation that produces identical output. Word tables are generated from `shared/mappings`, and both implementations are tested against `shared/fixtures`. See [CONTRIBUTING.md](https://github.com/codernirdesh/digit-to-words-nepali/blob/main/CONTRIBUTING.md).

<a href="https://github.com/codernirdesh/digit-to-words-nepali/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=codernirdesh/digit-to-words-nepali" />
</a>

## Support

For issues and questions, please [open an issue](https://github.com/codernirdesh/digit-to-words-nepali/issues).
