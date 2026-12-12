//! Exact decimal model: the integer digits and the rounded two-place fraction.
//!
//! No floating point and no big-integer arithmetic is involved. The integer
//! part is kept as at most [`MAX_SUPPORTED_DIGITS`] decimal digits in a fixed
//! array, and the fraction only ever needs its first three digits (§3).

use crate::error::ConversionError;
use crate::mappings::MAX_SUPPORTED_DIGITS;
use crate::validation::Syntax;

/// The rounded decimal part of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fraction {
    /// The fraction rounded half-up to two places, 0–99.
    pub(crate) rounded: u8,
    /// How many fraction digits the caller wrote, capped at 2.
    pub(crate) written: u8,
}

/// A non-negative number within the supported range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DecimalNumber {
    /// Integer digits (values 0–9), most significant first, without leading
    /// zeros. Only `digits[..len]` is meaningful; `len == 0` means zero.
    digits: [u8; MAX_SUPPORTED_DIGITS],
    len: usize,
    /// `None` when the input had no fraction or it rounded up to a whole one.
    pub(crate) fraction: Option<Fraction>,
}

impl DecimalNumber {
    /// The integer digits, most significant first; empty for zero.
    pub(crate) fn integer_digits(&self) -> &[u8] {
        &self.digits[..self.len]
    }

    pub(crate) fn from_u128(mut value: u128) -> Self {
        // u128::MAX has 39 digits, within the 41 supported.
        let mut reversed = [0_u8; MAX_SUPPORTED_DIGITS];
        let mut len = 0;
        while value > 0 {
            reversed[len] = (value % 10) as u8;
            value /= 10;
            len += 1;
        }
        let mut digits = [0_u8; MAX_SUPPORTED_DIGITS];
        for i in 0..len {
            digits[i] = reversed[len - 1 - i];
        }
        Self {
            digits,
            len,
            fraction: None,
        }
    }

    /// Evaluates parsed text exactly. Work and memory are bounded by the
    /// length of the text, whatever its exponent.
    pub(crate) fn from_syntax(syntax: &Syntax<'_>) -> Result<Self, ConversionError> {
        let int_len = syntax.int_digits.len();
        let total = int_len + syntax.frac_digits.len();
        let point = syntax.point;
        // The mantissa digits `int_digits ‖ frac_digits`, without concatenating.
        let digit_at = |k: usize| -> u8 {
            if k < int_len {
                syntax.int_digits[k] - b'0'
            } else {
                syntax.frac_digits[k - int_len] - b'0'
            }
        };
        let total_i = total as i128;

        // Integer part: positions [0, point) of the mantissa, padded with zeros
        // past its end.
        let mut number = Self {
            digits: [0; MAX_SUPPORTED_DIGITS],
            len: 0,
            fraction: None,
        };
        if point > 0 {
            let stored = usize::try_from(point.min(total_i)).unwrap_or(total);
            if let Some(first) = (0..stored).find(|&k| digit_at(k) != 0) {
                let significant = point - first as i128;
                if significant > MAX_SUPPORTED_DIGITS as i128 {
                    return Err(ConversionError::OutOfRange);
                }
                // `significant` is at most 41 here, so these casts are exact.
                let significant = usize::try_from(significant).unwrap_or(MAX_SUPPORTED_DIGITS);
                for (i, slot) in number.digits[..significant].iter_mut().enumerate() {
                    let k = first + i;
                    *slot = if k < stored { digit_at(k) } else { 0 };
                }
                number.len = significant;
            }
        }

        // Fraction: positions [point, total). It exists only if point < total.
        if point < total_i {
            let fraction_len = total_i - point;
            let fraction_digit = |j: i128| -> u32 {
                if j >= fraction_len {
                    return 0;
                }
                // Positions before the mantissa (k < 0) are leading zeros.
                usize::try_from(point + j).map_or(0, |k| u32::from(digit_at(k)))
            };
            let first_three = fraction_digit(0) * 100 + fraction_digit(1) * 10 + fraction_digit(2);
            let rounded = (first_three + 5) / 10;
            if rounded == 100 {
                number.increment()?;
            } else {
                number.fraction = Some(Fraction {
                    rounded: u8::try_from(rounded).unwrap_or(0), // < 100
                    written: if fraction_len >= 2 { 2 } else { 1 },
                });
            }
        }

        Ok(number)
    }

    /// Adds one to the integer part (a rounding carry).
    fn increment(&mut self) -> Result<(), ConversionError> {
        for slot in self.digits[..self.len].iter_mut().rev() {
            if *slot == 9 {
                *slot = 0;
            } else {
                *slot += 1;
                return Ok(());
            }
        }
        // Every digit was 9 (or the number was zero): it gains a leading 1.
        if self.len == MAX_SUPPORTED_DIGITS {
            return Err(ConversionError::OutOfRange);
        }
        self.digits.copy_within(..self.len, 1);
        self.digits[0] = 1;
        self.len += 1;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unnecessary_wraps)]
mod tests {
    use super::*;
    use crate::validation::parse_text;

    fn eval(s: &str) -> Result<(String, Option<(u8, u8)>), ConversionError> {
        let n = DecimalNumber::from_syntax(&parse_text(s).expect("valid syntax"))?;
        let int: String = n
            .integer_digits()
            .iter()
            .map(|d| char::from(b'0' + d))
            .collect();
        Ok((
            if int.is_empty() { "0".into() } else { int },
            n.fraction.map(|f| (f.rounded, f.written)),
        ))
    }

    fn ok(
        int: &str,
        fraction: Option<(u8, u8)>,
    ) -> Result<(String, Option<(u8, u8)>), ConversionError> {
        Ok((int.into(), fraction))
    }

    #[test]
    fn integers_and_leading_zeros() {
        assert_eq!(eval("0"), ok("0", None));
        assert_eq!(eval("000"), ok("0", None));
        assert_eq!(eval("007"), ok("7", None));
        assert_eq!(eval("1234"), ok("1234", None));
    }

    #[test]
    fn fractions_round_half_up_exactly() {
        assert_eq!(eval("1.5"), ok("1", Some((50, 1))));
        assert_eq!(eval("1.50"), ok("1", Some((50, 2))));
        assert_eq!(eval("1.05"), ok("1", Some((5, 2))));
        assert_eq!(eval("1.567"), ok("1", Some((57, 2))));
        assert_eq!(eval("1.145"), ok("1", Some((15, 2))));
        assert_eq!(eval("1.144999"), ok("1", Some((14, 2))));
        assert_eq!(eval("0.009"), ok("0", Some((1, 2))));
        assert_eq!(eval("0.004"), ok("0", Some((0, 2))));
        assert_eq!(eval("1.999"), ok("2", None));
        assert_eq!(eval("9.995"), ok("10", None));
        assert_eq!(eval("0.995"), ok("1", None));
    }

    #[test]
    fn scientific_notation_matches_expansion_rules() {
        assert_eq!(eval("1.5e3"), ok("1500", None));
        assert_eq!(eval("1.5e1"), ok("15", None)); // no fraction when p >= len
        assert_eq!(eval("1.50e1"), ok("15", Some((0, 1)))); // "15.0"
        assert_eq!(eval("1.55e1"), ok("15", Some((50, 1))));
        assert_eq!(eval("50e-1"), ok("5", Some((0, 1))));
        assert_eq!(eval("5e-1"), ok("0", Some((50, 1))));
        assert_eq!(eval("5e-3"), ok("0", Some((1, 2))));
        assert_eq!(eval("4e-3"), ok("0", Some((0, 2))));
        assert_eq!(eval("1e-7"), ok("0", Some((0, 2))));
        assert_eq!(eval("0.0001e4"), ok("1", None));
        assert_eq!(eval("0e999999999"), ok("0", None));
        assert_eq!(eval("1e-999999999999"), ok("0", Some((0, 2))));
    }

    #[test]
    fn range_is_checked_after_rounding() {
        let max = "9".repeat(41);
        assert_eq!(eval(&max), ok(&max, None));
        assert_eq!(eval(&format!("{max}.994")), ok(&max, Some((99, 2))));
        assert_eq!(
            eval(&format!("{max}.995")),
            Err(ConversionError::OutOfRange)
        );
        assert_eq!(
            eval(&format!("1{}", "0".repeat(41))),
            Err(ConversionError::OutOfRange)
        );
        assert_eq!(eval(&format!("{}{max}", "0".repeat(1000))), ok(&max, None));
        assert_eq!(eval("1e40"), ok(&format!("1{}", "0".repeat(40)), None));
        assert_eq!(eval("1e41"), Err(ConversionError::OutOfRange));
        assert_eq!(
            eval("1e999999999999999999999"),
            Err(ConversionError::OutOfRange)
        );
        assert_eq!(eval("0.00001e46"), Err(ConversionError::OutOfRange));
        assert_eq!(
            eval("0.00001e45"),
            ok(&format!("1{}", "0".repeat(40)), None)
        );
    }

    #[test]
    fn from_u128_matches_text() {
        for v in [
            0_u128,
            1,
            9,
            10,
            99,
            100,
            1234,
            u128::from(u64::MAX),
            u128::MAX,
        ] {
            let a = DecimalNumber::from_u128(v);
            let b = DecimalNumber::from_syntax(&parse_text(&v.to_string()).unwrap()).unwrap();
            assert_eq!(a, b, "{v}");
        }
    }
}
