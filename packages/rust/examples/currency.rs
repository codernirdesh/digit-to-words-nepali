//! Currency formatting. Run with `cargo run --example currency`.

use digit_to_words_nepali::{ConverterConfig, digit_to_english_words, digit_to_nepali_words};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let npr = ConverterConfig::default().with_currency_mode(true);
    let rupees = ConverterConfig::default()
        .with_currency_mode(true)
        .with_currency("Rupees")
        .with_currency_decimal_suffix("paisa");

    for amount in ["1", "1.5", "1250.75", "99.999", "1500000.05"] {
        println!("{amount:>12}  {}", digit_to_nepali_words(amount, &npr)?);
        println!("{:>12}  {}", "", digit_to_english_words(amount, &rupees)?);
    }

    // Decimal digits one by one, or no currency word at all.
    let spelled = npr.clone().with_individual_decimal_digits(true);
    println!("{}", digit_to_nepali_words("12.34", &spelled)?);
    println!(
        "{}",
        digit_to_nepali_words("12.34", &npr.with_currency(""))?
    );

    Ok(())
}
