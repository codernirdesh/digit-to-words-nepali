//! Rust-specific API behaviour. Shared conversion semantics are covered by
//! `tests/fixtures.rs`, which runs the cross-language fixtures.

// Borrowed inputs are deliberate: they exercise the `&T: Numeric` impls.
#![allow(clippy::needless_borrows_for_generic_args)]

use std::borrow::Cow;
use std::time::{Duration, Instant};

use digit_to_words_nepali::{
    ConversionError, ConverterConfig, CustomScales, CustomUnits, Language, MAX_SUPPORTED_DIGITS,
    MAX_SUPPORTED_INTEGER, Scale, WordMapping, digit_to_english_words, digit_to_nepali_words,
    english_to_unicode_number, is_valid_number, unicode_to_english_digits,
    unicode_to_english_number,
};

fn ne(input: impl digit_to_words_nepali::Numeric) -> Result<String, ConversionError> {
    digit_to_nepali_words(input, &ConverterConfig::default())
}

#[test]
fn readme_example() {
    assert_eq!(ne("1234").unwrap(), "एक हजार दुई सय चौँतिस");
}

#[test]
fn every_input_type_agrees() {
    let expected = ne("1234").unwrap();
    assert_eq!(ne(1234_u16).unwrap(), expected);
    assert_eq!(ne(1234_u32).unwrap(), expected);
    assert_eq!(ne(1234_u64).unwrap(), expected);
    assert_eq!(ne(1234_u128).unwrap(), expected);
    assert_eq!(ne(1234_usize).unwrap(), expected);
    assert_eq!(ne(1234_i16).unwrap(), expected);
    assert_eq!(ne(1234_i32).unwrap(), expected);
    assert_eq!(ne(1234_i64).unwrap(), expected);
    assert_eq!(ne(1234_i128).unwrap(), expected);
    assert_eq!(ne(1234_isize).unwrap(), expected);
    assert_eq!(ne(1234.0_f32).unwrap(), expected);
    assert_eq!(ne(1234.0_f64).unwrap(), expected);
    assert_eq!(ne(String::from("1234")).unwrap(), expected);
    assert_eq!(ne(&String::from("1234")).unwrap(), expected);
    assert_eq!(ne(Cow::Borrowed("1234")).unwrap(), expected);
    assert_eq!(ne(&&"1234").unwrap(), expected);
    assert_eq!(ne(255_u8).unwrap(), "दुई सय पचपन्न");
    assert_eq!(ne(-128_i8), Err(ConversionError::InvalidNumber));
}

#[test]
fn floats_use_shortest_round_trip_digits() {
    assert_eq!(ne(1.5_f64).unwrap(), "एक दशमलव पाँच");
    assert_eq!(ne(0.1_f32).unwrap(), "शून्य दशमलव एक"); // not 0.100000001…
    assert_eq!(ne(-0.0_f64).unwrap(), "शून्य");
    assert_eq!(ne(1e21_f64).unwrap(), "एक अङ्क");
    assert_eq!(ne(f64::NAN), Err(ConversionError::InvalidNumber));
    assert_eq!(ne(f64::INFINITY), Err(ConversionError::InvalidNumber));
    assert_eq!(ne(f64::NEG_INFINITY), Err(ConversionError::InvalidNumber));
    assert_eq!(ne(-0.5_f64), Err(ConversionError::InvalidNumber));
    assert_eq!(ne(f64::MAX), Err(ConversionError::OutOfRange));
    assert_eq!(ne(f64::MIN_POSITIVE).unwrap(), "शून्य");
}

#[test]
fn maximum_supported_integer() {
    assert_eq!(MAX_SUPPORTED_INTEGER.len(), MAX_SUPPORTED_DIGITS);
    assert!(MAX_SUPPORTED_INTEGER.bytes().all(|b| b == b'9'));
    let words = ne(MAX_SUPPORTED_INTEGER).unwrap();
    assert!(words.starts_with("उनान्सय अदन्त सिंघर उनान्सय महासिंघर"));
    assert!(words.ends_with("उनान्सय हजार नौ सय उनान्सय"));
    assert_eq!(
        ne(format!("{MAX_SUPPORTED_INTEGER}.99")).unwrap(),
        format!("{words} दशमलव नौ नौ")
    );
    assert_eq!(
        ne(format!("{MAX_SUPPORTED_INTEGER}.995")),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(
        ne(format!("1{}", "0".repeat(41))),
        Err(ConversionError::OutOfRange)
    );
}

#[test]
fn hostile_inputs_are_cheap() {
    let start = Instant::now();
    assert_eq!(
        ne("1e999999999999999999999999999"),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(ne("1e-999999999999999999999999999").unwrap(), "शून्य");
    assert_eq!(ne("0e999999999999999999999999999").unwrap(), "शून्य");
    assert_eq!(
        ne(format!("1e{}", "9".repeat(100_000))),
        Err(ConversionError::OutOfRange)
    );
    assert_eq!(ne("9".repeat(5_000_000)), Err(ConversionError::OutOfRange));
    assert_eq!(ne(format!("{}7", "0".repeat(5_000_000))).unwrap(), "सात");
    assert_eq!(
        ne(format!("1.{}", "4".repeat(5_000_000))).unwrap(),
        "एक दशमलव चार चार"
    );
    assert_eq!(
        ne(format!("{}x", "1".repeat(5_000_000))),
        Err(ConversionError::InvalidNumber)
    );
    // Generous bound for slow debug builds on CI; release builds take ~10 ms.
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "took {:?}",
        start.elapsed()
    );
}

#[test]
fn output_is_not_oversized() {
    let words = ne(MAX_SUPPORTED_INTEGER).unwrap();
    assert!(
        words.capacity() <= words.len() * 2,
        "{} bytes for {}",
        words.capacity(),
        words.len()
    );
}

#[test]
fn concurrent_conversions_are_independent() {
    let plain = ConverterConfig::default();
    let custom = ConverterConfig::default().with_units(
        CustomUnits::new()
            .with(21, WordMapping::new("TWENTY-ONE", "एक्काइस!"))
            .unwrap(),
    );
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8_u64)
            .map(|t| {
                let (plain, custom) = (&plain, &custom);
                scope.spawn(move || {
                    for i in 0..2_000_u64 {
                        let n = t * 1_000_003 + i;
                        let a = digit_to_english_words(n, plain).unwrap();
                        let b = digit_to_english_words(n, custom).unwrap();
                        // Custom words in one call never leak into another.
                        assert!(!a.contains("TWENTY-ONE"), "{n}: {a}");
                        assert_eq!(b, a.replace("twenty one", "TWENTY-ONE"), "{n}");
                        assert_eq!(digit_to_english_words(n, plain).unwrap(), a);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    });
}

#[test]
fn types_are_thread_safe() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ConverterConfig>();
    assert_send_sync::<ConversionError>();
    assert_send_sync::<CustomUnits>();
    assert_send_sync::<CustomScales>();
    assert_send_sync::<Scale>();
}

#[test]
fn error_trait_and_codes() {
    let err: Box<dyn std::error::Error> = Box::new(ne("abc").unwrap_err());
    assert_eq!(err.to_string(), "Input must contain only valid digits");
    assert_eq!(
        ne("1e41").unwrap_err().to_string(),
        "Input exceeds maximum supported value (10^41 - 1)"
    );
    assert_eq!(ne("1e41").unwrap_err().code(), "out_of_range");
}

#[test]
fn custom_unit_keys_are_validated() {
    let mut units = CustomUnits::new();
    assert_eq!(units.insert(99, WordMapping::new("x", "y")), Ok(None));
    assert_eq!(
        units.insert(100, WordMapping::new("x", "y")),
        Err(ConversionError::InvalidCustomMapping)
    );
    assert_eq!(
        units.insert(99, WordMapping::new("z", "w")),
        Ok(Some(WordMapping::new("x", "y")))
    );
    assert_eq!(units.len(), 1);
    assert_eq!(units.remove(99), Some(WordMapping::new("z", "w")));
    assert!(units.is_empty());
}

#[test]
fn custom_scales_by_enum() {
    let scales: CustomScales = [
        (Scale::Crore, WordMapping::new("CR", "क")),
        (Scale::AdantaSinghar, WordMapping::new("AS", "अ")),
    ]
    .into_iter()
    .collect();
    let config = ConverterConfig::default().with_scales(scales);
    assert_eq!(
        digit_to_english_words("10000000", &config).unwrap(),
        "one CR"
    );
    assert_eq!(digit_to_english_words("1e39", &config).unwrap(), "one AS");
    assert_eq!(digit_to_nepali_words("1e39", &config).unwrap(), "एक अ");
}

#[test]
fn scale_table() {
    assert_eq!(Scale::ALL.len(), 20);
    assert_eq!(Scale::ALL[0], Scale::Hundred);
    assert_eq!(Scale::ALL[19], Scale::AdantaSinghar);
    for scale in Scale::ALL {
        assert_eq!(Scale::from_exponent(scale.exponent()), Some(scale));
        assert_eq!(Scale::from_value(scale.value()), Some(scale));
        assert_eq!(
            u32::try_from(scale.value().len()).unwrap(),
            scale.exponent() + 1
        );
        assert_eq!(
            digit_to_english_words(scale.value(), &ConverterConfig::default()).unwrap(),
            format!("one {}", scale.name(Language::English))
        );
    }
    assert!(Scale::ALL.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn language_helpers() {
    assert_eq!("ne".parse::<Language>(), Ok(Language::Nepali));
    assert_eq!("EN".parse::<Language>(), Ok(Language::English));
    assert!("np".parse::<Language>().is_err());
    assert_eq!(Language::English.to_string(), "en");
    assert_eq!(Language::default(), Language::Nepali);
    assert_eq!(Language::Nepali.number_word(0), Some("शून्य"));
}

#[test]
fn english_entry_point_keeps_english_defaults() {
    let config = ConverterConfig::default().with_lang(Language::Nepali);
    assert_eq!(
        digit_to_english_words("1.5", &config).unwrap(),
        "एक point पाँच"
    );
    let config = ConverterConfig::default().with_lang(Language::English);
    assert_eq!(
        digit_to_nepali_words("1.5", &config).unwrap(),
        "one point five"
    );
}

#[test]
fn unicode_helpers() {
    assert_eq!(
        english_to_unicode_number(u128::MAX)
            .unwrap()
            .chars()
            .count(),
        39
    );
    assert_eq!(
        unicode_to_english_digits(&english_to_unicode_number(MAX_SUPPORTED_INTEGER).unwrap())
            .unwrap(),
        MAX_SUPPORTED_INTEGER
    );
    assert_eq!(
        unicode_to_english_number("१८४४६७४४०७३७०९५५१६१५"),
        Ok(u64::MAX)
    );
    assert_eq!(
        unicode_to_english_number("१८४४६७४४०७३७०९५५१६१६"),
        Err(ConversionError::NumberTooLarge)
    );
    assert_eq!(
        unicode_to_english_number(""),
        Err(ConversionError::EmptyInput)
    );
}

#[test]
fn validity_is_syntax_only() {
    assert!(is_valid_number("1e999999999"));
    assert!(is_valid_number(u128::MAX));
    assert!(is_valid_number(0.5_f32));
    assert!(!is_valid_number(-1_i64));
    assert!(!is_valid_number(f32::NAN));
    assert!(!is_valid_number(""));
}
