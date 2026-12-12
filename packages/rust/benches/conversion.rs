//! Dependency-free micro-benchmarks. Run with `cargo bench`.
//!
//! Each case is timed over enough iterations to take roughly half a second;
//! the median of five runs is reported as nanoseconds per conversion.

use std::hint::black_box;
use std::time::{Duration, Instant};

use digit_to_words_nepali::{
    ConverterConfig, CustomScales, CustomUnits, MAX_SUPPORTED_INTEGER, Scale, WordMapping,
    digit_to_english_words, digit_to_nepali_words, english_to_unicode_number, is_valid_number,
    unicode_to_english_digits,
};

#[allow(clippy::cast_precision_loss)] // nanosecond timings need no more precision
fn bench(name: &str, mut f: impl FnMut()) {
    // Calibrate the iteration count.
    let mut iterations: u64 = 1;
    loop {
        let start = Instant::now();
        for _ in 0..iterations {
            f();
        }
        if start.elapsed() > Duration::from_millis(100) {
            break;
        }
        iterations *= 2;
    }
    let mut samples: Vec<f64> = (0..5)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..iterations {
                f();
            }
            start.elapsed().as_nanos() as f64 / iterations as f64
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    println!("{name:<44} {:>10.1} ns/iter", samples[2]);
}

fn main() {
    let default = ConverterConfig::default();
    let currency = ConverterConfig::default().with_currency_mode(true);
    let custom = ConverterConfig::default()
        .with_units(
            CustomUnits::new()
                .with(1, WordMapping::new("a", "एउटा"))
                .unwrap(),
        )
        .with_scales(CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख")));
    let long_zeros = format!("{}1", "0".repeat(100_000));

    bench("ne small integer (\"42\")", || {
        black_box(digit_to_nepali_words(black_box("42"), &default).unwrap());
    });
    bench("ne typical (\"1234567\")", || {
        black_box(digit_to_nepali_words(black_box("1234567"), &default).unwrap());
    });
    bench("en typical (u64 1234567)", || {
        black_box(digit_to_english_words(black_box(1_234_567_u64), &default).unwrap());
    });
    bench("ne u128::MAX", || {
        black_box(digit_to_nepali_words(black_box(u128::MAX), &default).unwrap());
    });
    bench("ne worst case (41 nines)", || {
        black_box(digit_to_nepali_words(black_box(MAX_SUPPORTED_INTEGER), &default).unwrap());
    });
    bench("en worst case (41 nines)", || {
        black_box(digit_to_english_words(black_box(MAX_SUPPORTED_INTEGER), &default).unwrap());
    });
    bench("ne decimal (\"1234.567\")", || {
        black_box(digit_to_nepali_words(black_box("1234.567"), &default).unwrap());
    });
    bench("ne currency (\"1250.75\")", || {
        black_box(digit_to_nepali_words(black_box("1250.75"), &currency).unwrap());
    });
    bench("ne f64 (1234.5)", || {
        black_box(digit_to_nepali_words(black_box(1234.5_f64), &default).unwrap());
    });
    bench("en custom mappings (\"100000\")", || {
        black_box(digit_to_english_words(black_box("100000"), &custom).unwrap());
    });
    bench("scientific notation (\"1.5e20\")", || {
        black_box(digit_to_nepali_words(black_box("1.5e20"), &default).unwrap());
    });
    bench("reject huge exponent (\"1e999999999\")", || {
        black_box(digit_to_nepali_words(black_box("1e999999999"), &default).unwrap_err());
    });
    bench("reject invalid (\"12a34\")", || {
        black_box(digit_to_nepali_words(black_box("12a34"), &default).unwrap_err());
    });
    bench("100k leading zeros then \"1\"", || {
        black_box(digit_to_nepali_words(black_box(long_zeros.as_str()), &default).unwrap());
    });
    bench("is_valid_number (\"1234.56\")", || {
        black_box(is_valid_number(black_box("1234.56")));
    });
    bench("english_to_unicode_number (\"1234567890\")", || {
        black_box(english_to_unicode_number(black_box("1234567890")).unwrap());
    });
    bench("unicode_to_english_digits (10 digits)", || {
        black_box(unicode_to_english_digits(black_box("१२३४५६७८९०")).unwrap());
    });
}
