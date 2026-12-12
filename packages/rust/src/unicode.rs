//! Conversion between ASCII digits and Nepali (Devanagari) digits `०`–`९`.

use crate::error::ConversionError;
use crate::mappings::NEPALI_DIGITS;
use crate::validation::sealed::Input;
use crate::validation::{Numeric, js_trim};

const NEPALI_ZERO: u32 = '०' as u32;

fn nepali_digit_value(c: char) -> Option<u8> {
    let offset = u32::from(c).checked_sub(NEPALI_ZERO)?;
    u8::try_from(offset).ok().filter(|&d| d <= 9)
}

fn ascii_to_nepali(digits: &str) -> Result<String, ConversionError> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ConversionError::InvalidAsciiDigits);
    }
    // Each Nepali digit is three bytes of UTF-8.
    let mut out = String::with_capacity(digits.len() * 3);
    out.extend(digits.bytes().map(|b| NEPALI_DIGITS[usize::from(b - b'0')]));
    Ok(out)
}

/// Converts ASCII digits to Nepali Unicode digits.
///
/// Strings are trimmed of surrounding whitespace and keep their leading
/// zeros. Integers are written in full. Anything other than ASCII digits —
/// including signs, decimal points, and floats with a fraction or of 10²¹ or
/// more — is rejected.
///
/// # Errors
///
/// [`ConversionError::InvalidAsciiDigits`] if the input is not a non-empty
/// run of ASCII digits or a non-negative whole number.
///
/// # Examples
///
/// ```
/// use digit_to_words_nepali::english_to_unicode_number;
///
/// assert_eq!(english_to_unicode_number(2081)?, "२०८१");
/// assert_eq!(english_to_unicode_number(" 007 ")?, "००७");
/// assert!(english_to_unicode_number("12.5").is_err());
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
pub fn english_to_unicode_number(num: impl Numeric) -> Result<String, ConversionError> {
    match num.to_input() {
        Input::Text(text) => ascii_to_nepali(js_trim(text)),
        Input::Unsigned(value) => ascii_to_nepali(&value.to_string()),
        // JavaScript writes floats of 1e21 or more with an exponent.
        Input::Float(text, false) => ascii_to_nepali(&text),
        Input::Float(_, true) | Input::Negative | Input::InvalidFloat => {
            Err(ConversionError::InvalidAsciiDigits)
        }
    }
}

/// Converts Nepali Unicode digits to an ASCII digit string of any length.
///
/// The input is not trimmed, and leading zeros are kept.
///
/// # Errors
///
/// - [`ConversionError::EmptyInput`] for an empty string.
/// - [`ConversionError::InvalidNepaliDigits`] if any character is not one of
///   `०`–`९` (U+0966–U+096F).
///
/// # Examples
///
/// ```
/// use digit_to_words_nepali::unicode_to_english_digits;
///
/// assert_eq!(unicode_to_english_digits("००१२३")?, "00123");
/// assert!(unicode_to_english_digits("१2").is_err());
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
pub fn unicode_to_english_digits(text: &str) -> Result<String, ConversionError> {
    if text.is_empty() {
        return Err(ConversionError::EmptyInput);
    }
    // Every valid character is three bytes, so this is the exact length.
    let mut out = String::with_capacity(text.len() / 3);
    for c in text.chars() {
        let digit = nepali_digit_value(c).ok_or(ConversionError::InvalidNepaliDigits)?;
        out.push(char::from(b'0' + digit));
    }
    Ok(out)
}

/// Converts Nepali Unicode digits to a `u64`.
///
/// Use [`unicode_to_english_digits`] for values that may not fit, and pass the
/// result to a converter.
///
/// # Errors
///
/// - [`ConversionError::EmptyInput`] for an empty string.
/// - [`ConversionError::InvalidNepaliDigits`] for any other character.
/// - [`ConversionError::NumberTooLarge`] above `u64::MAX`.
///
/// # Examples
///
/// ```
/// use digit_to_words_nepali::unicode_to_english_number;
///
/// assert_eq!(unicode_to_english_number("२०८१")?, 2081);
/// assert_eq!(unicode_to_english_number("००५")?, 5);
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
pub fn unicode_to_english_number(text: &str) -> Result<u64, ConversionError> {
    if text.is_empty() {
        return Err(ConversionError::EmptyInput);
    }
    let mut value: u64 = 0;
    let mut overflowed = false;
    for c in text.chars() {
        let digit = nepali_digit_value(c).ok_or(ConversionError::InvalidNepaliDigits)?;
        // Keep validating after an overflow so a bad character still wins.
        match value
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(digit)))
        {
            Some(v) => value = v,
            None => overflowed = true,
        }
    }
    if overflowed {
        Err(ConversionError::NumberTooLarge)
    } else {
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_digit() {
        let ascii = "0123456789";
        let nepali = english_to_unicode_number(ascii).unwrap();
        assert_eq!(nepali, "०१२३४५६७८९");
        assert_eq!(unicode_to_english_digits(&nepali).unwrap(), ascii);
    }

    #[test]
    fn rejects_neighbouring_code_points() {
        // U+0965 (॥) and U+0970 (॰) sit either side of the digit block.
        assert_eq!(
            unicode_to_english_digits("\u{0965}"),
            Err(ConversionError::InvalidNepaliDigits)
        );
        assert_eq!(
            unicode_to_english_digits("\u{0970}"),
            Err(ConversionError::InvalidNepaliDigits)
        );
        assert_eq!(
            unicode_to_english_digits(" १"),
            Err(ConversionError::InvalidNepaliDigits)
        );
    }

    #[test]
    fn number_limits() {
        assert_eq!(
            unicode_to_english_number(&english_to_unicode_number(u64::MAX).unwrap()),
            Ok(u64::MAX)
        );
        let too_big = english_to_unicode_number(u128::from(u64::MAX) + 1).unwrap();
        assert_eq!(
            unicode_to_english_number(&too_big),
            Err(ConversionError::NumberTooLarge)
        );
        assert_eq!(
            unicode_to_english_number(&format!("{too_big}x")),
            Err(ConversionError::InvalidNepaliDigits)
        );
    }

    #[test]
    fn english_to_unicode_input_kinds() {
        assert_eq!(english_to_unicode_number(5.0_f64).unwrap(), "५");
        assert_eq!(
            english_to_unicode_number(1e20_f64).unwrap(),
            format!("१{}", "०".repeat(20))
        );
        assert_eq!(
            english_to_unicode_number(1e21_f64),
            Err(ConversionError::InvalidAsciiDigits)
        );
        assert_eq!(
            english_to_unicode_number(1.5_f64),
            Err(ConversionError::InvalidAsciiDigits)
        );
        assert_eq!(
            english_to_unicode_number(-1_i32),
            Err(ConversionError::InvalidAsciiDigits)
        );
        assert_eq!(
            english_to_unicode_number(""),
            Err(ConversionError::InvalidAsciiDigits)
        );
        assert_eq!(
            english_to_unicode_number("+1"),
            Err(ConversionError::InvalidAsciiDigits)
        );
    }
}
