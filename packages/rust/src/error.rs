//! Error type shared by every fallible function in the crate.

use core::fmt;

use crate::mappings::{
    MSG_EMPTY_INPUT, MSG_INVALID_ASCII_DIGITS, MSG_INVALID_CUSTOM_MAPPING,
    MSG_INVALID_NEPALI_DIGITS, MSG_INVALID_NUMBER, MSG_NUMBER_TOO_LARGE, MSG_OUT_OF_RANGE,
};

/// Why a conversion failed.
///
/// Each variant corresponds to one error code of the shared specification
/// (see [`ConversionError::code`]), and its [`Display`](fmt::Display) output is
/// the same message the TypeScript package throws.
///
/// ```
/// use digit_to_words_nepali::{digit_to_nepali_words, ConversionError, ConverterConfig};
///
/// let err = digit_to_nepali_words("-5", &ConverterConfig::default()).unwrap_err();
/// assert_eq!(err, ConversionError::InvalidNumber);
/// assert_eq!(err.to_string(), "Input must contain only valid digits");
/// assert_eq!(err.code(), "invalid_number");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConversionError {
    /// The input is not a non-negative decimal number: empty, negative,
    /// non-finite, malformed, or containing non-ASCII digits.
    InvalidNumber,
    /// The integer part, after decimal rounding, exceeds
    /// [`MAX_SUPPORTED_INTEGER`](crate::MAX_SUPPORTED_INTEGER) (10⁴¹ − 1).
    OutOfRange,
    /// A Unicode digit utility received an empty string.
    EmptyInput,
    /// A string contained something other than Nepali digits `०`–`९`.
    InvalidNepaliDigits,
    /// The input contained something other than ASCII digits `0`–`9`.
    InvalidAsciiDigits,
    /// A Nepali digit string does not fit in a `u64`.
    NumberTooLarge,
    /// A custom mapping key is not valid (a unit outside `0..=99`).
    InvalidCustomMapping,
}

impl ConversionError {
    /// The language-independent error code from the shared specification,
    /// such as `"out_of_range"`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidNumber => "invalid_number",
            Self::OutOfRange => "out_of_range",
            Self::EmptyInput => "empty_input",
            Self::InvalidNepaliDigits => "invalid_nepali_digits",
            Self::InvalidAsciiDigits => "invalid_ascii_digits",
            Self::NumberTooLarge => "number_too_large",
            Self::InvalidCustomMapping => "invalid_custom_mapping",
        }
    }

    const fn message(self) -> &'static str {
        match self {
            Self::InvalidNumber => MSG_INVALID_NUMBER,
            Self::OutOfRange => MSG_OUT_OF_RANGE,
            Self::EmptyInput => MSG_EMPTY_INPUT,
            Self::InvalidNepaliDigits => MSG_INVALID_NEPALI_DIGITS,
            Self::InvalidAsciiDigits => MSG_INVALID_ASCII_DIGITS,
            Self::NumberTooLarge => MSG_NUMBER_TOO_LARGE,
            Self::InvalidCustomMapping => MSG_INVALID_CUSTOM_MAPPING,
        }
    }
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for ConversionError {}

#[cfg(test)]
mod tests {
    use super::ConversionError;

    #[test]
    fn codes_and_messages_are_distinct() {
        let all = [
            ConversionError::InvalidNumber,
            ConversionError::OutOfRange,
            ConversionError::EmptyInput,
            ConversionError::InvalidNepaliDigits,
            ConversionError::InvalidAsciiDigits,
            ConversionError::NumberTooLarge,
            ConversionError::InvalidCustomMapping,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.code(), b.code());
                assert_ne!(a.to_string(), b.to_string());
            }
        }
    }
}
