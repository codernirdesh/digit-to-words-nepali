//! Number-to-words conversion (§5–§9 of the specification).

use crate::config::{ConverterConfig, Language, Resolved, Word};
use crate::decimal::DecimalNumber;
use crate::error::ConversionError;
use crate::mappings::Scale;
use crate::validation::sealed::Input;
use crate::validation::{Numeric, is_js_whitespace, parse_text};

/// Converts a number to Nepali words.
///
/// Set [`ConverterConfig::lang`] to [`Language::English`] for English words;
/// the English language defaults then apply, exactly as if
/// [`digit_to_english_words`] had been called.
///
/// # Errors
///
/// - [`ConversionError::InvalidNumber`] if `num` is not a non-negative number
///   (see [`Numeric`] and [`is_valid_number`](crate::is_valid_number)).
/// - [`ConversionError::OutOfRange`] if the integer part, after rounding the
///   decimal part, exceeds [`MAX_SUPPORTED_INTEGER`](crate::MAX_SUPPORTED_INTEGER).
///
/// # Examples
///
/// ```
/// use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig};
///
/// let config = ConverterConfig::default();
/// assert_eq!(digit_to_nepali_words("1234", &config)?, "एक हजार दुई सय चौँतिस");
/// assert_eq!(digit_to_nepali_words(100_000_u32, &config)?, "एक लाख");
/// assert_eq!(digit_to_nepali_words("1.05", &config)?, "एक दशमलव शून्य पाँच");
///
/// let currency = ConverterConfig::default().with_currency_mode(true);
/// assert_eq!(digit_to_nepali_words("1.5", &currency)?, "रुपैयाँ एक पैसा पचास");
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
pub fn digit_to_nepali_words(
    num: impl Numeric,
    config: &ConverterConfig,
) -> Result<String, ConversionError> {
    let lang = config.lang.unwrap_or(Language::Nepali);
    convert(&num.to_input(), &Resolved::new(config, lang, lang))
}

/// Converts a number to English words, using the South Asian scales
/// (thousand, lakh, crore, arab, …).
///
/// The English currency and decimal defaults (`Dollars`, `point`, `cents`)
/// always apply here, even if [`ConverterConfig::lang`] selects Nepali words.
///
/// # Errors
///
/// As for [`digit_to_nepali_words`].
///
/// # Examples
///
/// ```
/// use digit_to_words_nepali::{digit_to_english_words, ConverterConfig};
///
/// let config = ConverterConfig::default();
/// assert_eq!(digit_to_english_words(1234, &config)?, "one thousand two hundred thirty four");
/// assert_eq!(digit_to_english_words("12500000", &config)?, "one crore twenty five lakh");
///
/// let rupees = ConverterConfig::default()
///     .with_currency_mode(true)
///     .with_currency("Rupees")
///     .with_currency_decimal_suffix("paisa");
/// assert_eq!(digit_to_english_words("10.50", &rupees)?, "Rupees ten paisa fifty");
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
pub fn digit_to_english_words(
    num: impl Numeric,
    config: &ConverterConfig,
) -> Result<String, ConversionError> {
    let lang = config.lang.unwrap_or(Language::English);
    convert(
        &num.to_input(),
        &Resolved::new(config, lang, Language::English),
    )
}

fn evaluate(input: &Input<'_>) -> Result<DecimalNumber, ConversionError> {
    match input {
        Input::Text(text) => {
            DecimalNumber::from_syntax(&parse_text(text).ok_or(ConversionError::InvalidNumber)?)
        }
        Input::Float(text, _) => {
            DecimalNumber::from_syntax(&parse_text(text).ok_or(ConversionError::InvalidNumber)?)
        }
        Input::Unsigned(value) => Ok(DecimalNumber::from_u128(*value)),
        Input::Negative | Input::InvalidFloat => Err(ConversionError::InvalidNumber),
    }
}

/// Accumulates words with the formatting rules of §9: words are separated by
/// single spaces, empty words vanish, and whitespace inside a word collapses.
struct Words {
    out: String,
}

impl Words {
    /// Appends configuration text, normalising its whitespace.
    fn push(&mut self, text: &str) {
        for token in text.split(is_js_whitespace).filter(|t| !t.is_empty()) {
            self.push_clean(token);
        }
    }

    fn push_word(&mut self, word: Word<'_>) {
        match word {
            Word::Builtin(word) => self.push_clean(word),
            Word::Custom(word) => self.push(word),
        }
    }

    /// Appends text that is already non-empty and normalised.
    fn push_clean(&mut self, word: &str) {
        if !self.out.is_empty() {
            self.out.push(' ');
        }
        self.out.push_str(word);
    }
}

/// Reads up to two digits as a number.
fn group_value(digits: &[u8]) -> u8 {
    digits.iter().fold(0, |acc, d| acc * 10 + d)
}

fn convert(input: &Input<'_>, config: &Resolved<'_>) -> Result<String, ConversionError> {
    let number = evaluate(input)?;
    let integer = number.integer_digits();

    // Roughly 25 bytes per digit covers the longest Devanagari words.
    let mut words = Words {
        out: String::with_capacity(32 + integer.len() * 25),
    };

    if config.is_currency {
        words.push(config.currency);
    }

    if integer.is_empty() {
        words.push_word(config.unit(0));
    } else {
        push_integer(&mut words, integer, config);
    }

    if let Some(fraction) = number.fraction {
        if config.include_decimal && fraction.rounded != 0 {
            words.push(if config.is_currency {
                config.currency_decimal_suffix
            } else {
                config.decimal_suffix
            });
            if config.individual_decimal_digits {
                let digits = [fraction.rounded / 10, fraction.rounded % 10];
                let spoken = if config.pad_decimal_digits {
                    2
                } else {
                    usize::from(fraction.written)
                };
                for &digit in &digits[..spoken] {
                    words.push_word(config.unit(digit));
                }
            } else {
                words.push_word(config.unit(fraction.rounded));
            }
        }
    }

    Ok(words.out)
}

/// Emits a non-zero integer of at most 41 digits, largest group first.
fn push_integer(words: &mut Words, digits: &[u8], config: &Resolved<'_>) {
    let len = digits.len();
    // Two-digit groups for thousand (10³) and above, read from the top.
    for scale in Scale::ALL.iter().rev().filter(|s| s.exponent() >= 3) {
        let low = scale.exponent() as usize; // digits below this group
        if len <= low {
            continue;
        }
        let start = len.saturating_sub(low + 2);
        let value = group_value(&digits[start..len - low]);
        if value > 0 {
            words.push_word(config.unit(value));
            words.push_word(config.scale(*scale));
        }
    }
    // Hundreds digit.
    if len >= 3 && digits[len - 3] > 0 {
        words.push_word(config.unit(digits[len - 3]));
        words.push_word(config.scale(Scale::Hundred));
    }
    // Last two digits.
    let units = group_value(&digits[len.saturating_sub(2)..]);
    if units > 0 {
        words.push_word(config.unit(units));
    }
}

#[cfg(test)]
#[allow(clippy::cast_possible_truncation)]
mod tests {
    use super::*;

    /// A straightforward recursive reference, mirroring the original
    /// TypeScript algorithm, for values that fit in a u128.
    fn reference(n: u128, out: &mut Vec<&'static str>) {
        if n == 0 {
            return;
        }
        let scale = Scale::ALL
            .iter()
            .rev()
            .filter(|s| s.exponent() <= 38) // 10^39 exceeds u128
            .find(|s| 10_u128.pow(s.exponent()) <= n);
        match scale {
            None => out.push(Language::Nepali.number_word(n as u8).unwrap()),
            Some(scale) => {
                let base = 10_u128.pow(scale.exponent());
                let (q, r) = (n / base, n % base);
                if q > 99 {
                    reference(q, out);
                } else {
                    out.push(Language::Nepali.number_word(q as u8).unwrap());
                }
                out.push(scale.name(Language::Nepali));
                reference(r, out);
            }
        }
    }

    fn words(n: u128) -> String {
        digit_to_nepali_words(n, &ConverterConfig::default()).unwrap()
    }

    #[test]
    fn matches_recursive_reference() {
        // Deterministic xorshift sweep over every digit length that fits in u128.
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..20_000 {
            let digits = (next() % 38 + 1) as u32;
            let n = ((u128::from(next()) << 64) | u128::from(next())) % 10_u128.pow(digits);
            let mut expected = Vec::new();
            reference(n, &mut expected);
            let expected = if n == 0 {
                "शून्य".to_string()
            } else {
                expected.join(" ")
            };
            assert_eq!(words(n), expected, "{n}");
        }
    }

    #[test]
    fn scale_boundaries() {
        assert_eq!(words(99), "उनान्सय");
        assert_eq!(words(100), "एक सय");
        assert_eq!(words(999), "नौ सय उनान्सय");
        assert_eq!(words(1000), "एक हजार");
        assert_eq!(words(99_999), "उनान्सय हजार नौ सय उनान्सय");
        assert_eq!(words(100_000), "एक लाख");
        assert_eq!(words(10_000_000), "एक करोड");
        assert_eq!(words(1_000_000_000), "एक अरब");
    }

    #[test]
    fn whitespace_rules() {
        let mut w = Words { out: String::new() };
        for word in ["", "  a  b ", "\u{FEFF}", "c\u{3000}d"] {
            w.push(word);
        }
        assert_eq!(w.out, "a b c d");
    }
}
