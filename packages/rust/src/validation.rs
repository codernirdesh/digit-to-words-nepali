//! Accepted input types and the syntax rules of the specification (§2).

use std::borrow::Cow;
use std::fmt;

/// A value that can be converted: a string, an integer primitive, or a float.
///
/// Implemented for `str`, `String`, `Cow<str>`, every integer primitive,
/// `f32`, `f64`, and references to any of these. The trait is sealed.
///
/// - **Strings** are the lossless choice: they accept the full 41-digit range,
///   exact decimals with trailing zeros (`"1.50"`), and scientific notation.
/// - **Integers** convert exactly; negative values are rejected.
/// - **Floats** are first written in their shortest round-trip form, so
///   `1.50_f64` is read as `1.5`. `NaN`, infinities and negative values are
///   rejected; `-0.0` is zero.
pub trait Numeric: sealed::Sealed {}

pub(crate) mod sealed {
    /// The normalized form of a [`Numeric`](super::Numeric) value.
    pub enum Input<'a> {
        /// Text as given by the caller (not yet trimmed).
        Text(&'a str),
        /// A non-negative integer.
        Unsigned(u128),
        /// A negative integer.
        Negative,
        /// A finite, non-negative float in shortest round-trip form. The
        /// flag is set when JavaScript's `String()` would have used
        /// exponential notation (value ≥ 10²¹).
        Float(String, bool),
        /// A NaN, an infinity, or a negative float.
        InvalidFloat,
    }

    pub trait Sealed {
        #[doc(hidden)]
        fn to_input(&self) -> Input<'_>;
    }
}

use sealed::{Input, Sealed};

impl Sealed for str {
    fn to_input(&self) -> Input<'_> {
        Input::Text(self)
    }
}
impl Numeric for str {}

impl Sealed for String {
    fn to_input(&self) -> Input<'_> {
        Input::Text(self)
    }
}
impl Numeric for String {}

impl Sealed for Cow<'_, str> {
    fn to_input(&self) -> Input<'_> {
        Input::Text(self)
    }
}
impl Numeric for Cow<'_, str> {}

impl<T: Sealed + ?Sized> Sealed for &T {
    fn to_input(&self) -> Input<'_> {
        (**self).to_input()
    }
}
impl<T: Numeric + ?Sized> Numeric for &T {}

macro_rules! unsigned {
    ($($t:ty),*) => {$(
        impl Sealed for $t {
            fn to_input(&self) -> Input<'_> {
                Input::Unsigned(u128::from(*self))
            }
        }
        impl Numeric for $t {}
    )*};
}
unsigned!(u8, u16, u32, u64, u128);

impl Sealed for usize {
    fn to_input(&self) -> Input<'_> {
        // usize is at most 64 bits on every supported target.
        Input::Unsigned(*self as u128)
    }
}
impl Numeric for usize {}

macro_rules! signed {
    ($($t:ty),*) => {$(
        impl Sealed for $t {
            fn to_input(&self) -> Input<'_> {
                match u128::try_from(*self) {
                    Ok(v) => Input::Unsigned(v),
                    Err(_) => Input::Negative,
                }
            }
        }
        impl Numeric for $t {}
    )*};
}
signed!(i8, i16, i32, i64, i128, isize);

fn float_input(value: f64, text: impl FnOnce() -> String) -> Input<'static> {
    if !value.is_finite() || value < 0.0 {
        Input::InvalidFloat
    } else if value == 0.0 {
        // Also covers -0.0, which JavaScript prints as "0".
        Input::Float(String::from("0"), false)
    } else {
        Input::Float(text(), value >= 1e21)
    }
}

/// Writes a finite, positive float the way JavaScript's `Number::toString`
/// chooses its digits, but always in plain (non-exponential) notation.
///
/// Both languages use the fewest significant digits that round-trip. When two
/// such digit strings are equally close to the exact binary value,
/// JavaScript picks the even one (`93960372381843.625` → `…843.62`), while
/// Rust's shortest `Display` may pick the other. Re-rounding the exact value
/// to the same number of digits with `{:.N e}`, which rounds ties to even,
/// gives JavaScript's choice.
fn shortest_plain<T: fmt::LowerExp>(value: T) -> String {
    let shortest = format!("{value:e}");
    let significant = shortest
        .split('e')
        .next()
        .unwrap_or("")
        .bytes()
        .filter(u8::is_ascii_digit)
        .count();
    let rounded = format!("{value:.prec$e}", prec = significant.saturating_sub(1));
    let (mantissa, exponent) = rounded.split_once('e').unwrap_or((&rounded, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i64 = exponent.parse().unwrap_or(0);

    // The decimal point sits after `point` digits.
    let point = exponent + 1;
    let len = i64::try_from(digits.len()).unwrap_or(i64::MAX); // at most 17 digits
    if point <= 0 {
        format!(
            "0.{}{digits}",
            "0".repeat(usize::try_from(-point).unwrap_or(0))
        )
    } else if point >= len {
        format!(
            "{digits}{}",
            "0".repeat(usize::try_from(point - len).unwrap_or(0))
        )
    } else {
        let (int, frac) = digits.split_at(usize::try_from(point).unwrap_or(0));
        format!("{int}.{frac}")
    }
}

impl Sealed for f64 {
    fn to_input(&self) -> Input<'_> {
        float_input(*self, || shortest_plain(*self))
    }
}
impl Numeric for f64 {}

impl Sealed for f32 {
    fn to_input(&self) -> Input<'_> {
        // The shortest digits that round-trip as an f32, so 0.1_f32 is "0.1".
        float_input(f64::from(*self), || shortest_plain(*self))
    }
}
impl Numeric for f32 {}

/// ECMAScript `WhiteSpace` and `LineTerminator`, as used by `String.prototype.trim`
/// and the regular expression class `\s`.
pub(crate) fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// The digits of a syntactically valid number, before any arithmetic.
///
/// The value is `0.D₁D₂…Dₙ × 10^point` where `D = int_digits ‖ frac_digits`:
/// `point` is the position of the decimal point within `D`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Syntax<'a> {
    pub(crate) int_digits: &'a [u8],
    pub(crate) frac_digits: &'a [u8],
    pub(crate) point: i128,
}

/// Exponents are clamped to this magnitude. Anything beyond it is equally far
/// outside every bound the converter checks (41 integer digits, 3 decimals).
const EXPONENT_CLAMP: i64 = 1_000_000_000_000_000_000;

fn all_digits(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(u8::is_ascii_digit)
}

/// Applies the text rules of §2.3–2.4. Returns `None` for `invalid_number`.
pub(crate) fn parse_text(text: &str) -> Option<Syntax<'_>> {
    let s = js_trim(text).as_bytes();

    if let Some(e_at) = s.iter().position(|&b| b == b'e' || b == b'E') {
        // Scientific notation: [+-]? D+ (. D+)? [eE] [+-]? D+
        let (mantissa, exponent) = (&s[..e_at], &s[e_at + 1..]);
        let (negative, mantissa) = match mantissa.first() {
            Some(b'-') => (true, &mantissa[1..]),
            Some(b'+') => (false, &mantissa[1..]),
            _ => (false, mantissa),
        };
        let (int_digits, frac_digits) = split_point(mantissa)?;
        let exponent = parse_exponent(exponent)?;
        if negative {
            // "-0e0" expands to "-0": the sign alone makes it invalid.
            return None;
        }
        let point = int_digits.len() as i128 + i128::from(exponent);
        return Some(Syntax {
            int_digits,
            frac_digits,
            point,
        });
    }

    let (int_digits, frac_digits) = split_point(s)?;
    Some(Syntax {
        int_digits,
        frac_digits,
        point: int_digits.len() as i128,
    })
}

/// Splits `D+ (. D+)?` into its integer and fraction digits.
fn split_point(s: &[u8]) -> Option<(&[u8], &[u8])> {
    match s.iter().position(|&b| b == b'.') {
        Some(dot) => {
            let (int_digits, frac_digits) = (&s[..dot], &s[dot + 1..]);
            (all_digits(int_digits) && all_digits(frac_digits)).then_some((int_digits, frac_digits))
        }
        None => all_digits(s).then_some((s, &[][..])),
    }
}

/// Parses `[+-]? D+` with saturation at ±[`EXPONENT_CLAMP`].
fn parse_exponent(s: &[u8]) -> Option<i64> {
    let (negative, digits) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if !all_digits(digits) {
        return None;
    }
    let value = digits.iter().fold(0_i64, |acc, &d| {
        acc.saturating_mul(10)
            .saturating_add(i64::from(d - b'0'))
            .min(EXPONENT_CLAMP)
    });
    Some(if negative { -value } else { value })
}

/// Returns `true` if `num` is a non-negative number the converters accept,
/// without checking the supported range.
///
/// ```
/// use digit_to_words_nepali::is_valid_number;
///
/// assert!(is_valid_number("1234.5"));
/// assert!(is_valid_number("1e50")); // syntactically valid, though out of range
/// assert!(is_valid_number(42_u8));
/// assert!(!is_valid_number("-1"));
/// assert!(!is_valid_number("१२")); // Nepali digits: convert them first
/// assert!(!is_valid_number(f64::NAN));
/// ```
pub fn is_valid_number(num: impl Numeric) -> bool {
    match num.to_input() {
        Input::Text(text) => parse_text(text).is_some(),
        Input::Unsigned(_) | Input::Float(..) => true,
        Input::Negative | Input::InvalidFloat => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syntax(s: &str) -> Option<(String, String, i128)> {
        parse_text(s).map(|x| {
            (
                String::from_utf8(x.int_digits.to_vec()).unwrap(),
                String::from_utf8(x.frac_digits.to_vec()).unwrap(),
                x.point,
            )
        })
    }

    #[test]
    fn plain_numbers() {
        assert_eq!(syntax("123"), Some(("123".into(), String::new(), 3)));
        assert_eq!(syntax(" 1.50\n"), Some(("1".into(), "50".into(), 1)));
        assert_eq!(
            syntax("\u{FEFF}7\u{3000}"),
            Some(("7".into(), String::new(), 1))
        );
    }

    #[test]
    fn scientific_numbers() {
        assert_eq!(syntax("1.5e3"), Some(("1".into(), "5".into(), 4)));
        assert_eq!(syntax("+2E-2"), Some(("2".into(), String::new(), -1)));
        assert_eq!(
            syntax("1e999999999999999999999999"),
            Some(("1".into(), String::new(), 1 + i128::from(EXPONENT_CLAMP)))
        );
        assert_eq!(
            syntax("1e-999999999999999999999999"),
            Some(("1".into(), String::new(), 1 - i128::from(EXPONENT_CLAMP)))
        );
    }

    #[test]
    fn rejected_syntax() {
        for s in [
            "",
            " ",
            "-1",
            "+1",
            "1.",
            ".5",
            "1..2",
            "1.2.3",
            "1e",
            "e5",
            "1e+",
            "1.e5",
            "1e5.5",
            "-1e5",
            "-0e0",
            "1 2",
            "1,000",
            "0x10",
            "१२",
            "١",
            "NaN",
            "Infinity",
            "1_000",
            "\u{0085}1",
        ] {
            assert!(parse_text(s).is_none(), "{s:?} should be invalid");
        }
    }

    #[test]
    fn whitespace_matches_javascript() {
        assert!(is_js_whitespace('\u{FEFF}'));
        assert!(is_js_whitespace('\u{00A0}'));
        assert!(!is_js_whitespace('\u{0085}'));
        assert!(!is_js_whitespace('\u{200B}'));
    }

    #[test]
    fn float_text() {
        let text = |v: f64| match v.to_input() {
            Input::Float(t, e) => Some((t, e)),
            _ => None,
        };
        assert_eq!(text(1.5), Some(("1.5".into(), false)));
        assert_eq!(text(-0.0), Some(("0".into(), false)));
        assert_eq!(text(1e21), Some(("1000000000000000000000".into(), true)));
        assert_eq!(text(1e-7), Some(("0.0000001".into(), false)));
        assert_eq!(
            text(93_960_372_381_843.62),
            Some(("93960372381843.62".into(), false))
        );
        assert_eq!(
            text(5e-324),
            Some((format!("0.{}5", "0".repeat(323)), false))
        );
        assert_eq!(text(123.0), Some(("123".into(), false)));
        assert_eq!(text(-1.0), None);
        assert_eq!(text(f64::INFINITY), None);
    }
}
