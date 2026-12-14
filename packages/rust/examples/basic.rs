//! Basic conversions. Run with `cargo run --example basic`.

use digit_to_words_nepali::{
    ConverterConfig, Language, MAX_SUPPORTED_INTEGER, digit_to_english_words,
    digit_to_nepali_words, english_to_unicode_number, unicode_to_english_number,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ConverterConfig::default();

    for input in [
        "0",
        "1234",
        "100000",
        "12500000",
        "1756000000000",
        "1.5",
        "1.05",
        "0.009",
    ] {
        println!("{input:>16}  {}", digit_to_nepali_words(input, &config)?);
        println!("{:>16}  {}", "", digit_to_english_words(input, &config)?);
    }

    // Integer primitives work too, and so does the full 41-digit range.
    println!("{}", digit_to_nepali_words(2081_u16, &config)?);
    println!(
        "{}",
        digit_to_nepali_words(
            MAX_SUPPORTED_INTEGER,
            &config.clone().with_lang(Language::English)
        )?
    );

    // Nepali digits.
    let nepali = english_to_unicode_number(2081)?;
    println!("{nepali} = {}", unicode_to_english_number(&nepali)?);

    // Errors are values, never panics.
    match digit_to_nepali_words("1e41", &config) {
        Ok(words) => println!("{words}"),
        Err(err) => println!("1e41: {err} ({})", err.code()),
    }

    Ok(())
}
