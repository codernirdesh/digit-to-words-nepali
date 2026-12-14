//! Evaluates a shared fixture case (see `shared/specification.md` §12) with
//! the Rust implementation. Used by `tests/fixtures.rs` and by the
//! `parity` example that `scripts/verify-parity.mjs` drives.

use digit_to_words_nepali::{
    ConversionError, ConverterConfig, CustomScales, CustomUnits, Language, Numeric, Scale,
    WordMapping, digit_to_english_words, digit_to_nepali_words, english_to_unicode_number,
    is_valid_number, unicode_to_english_digits, unicode_to_english_number,
};
use serde_json::{Map, Value, json};

/// A fixture input, typed as `inputType` says.
enum TypedInput<'a> {
    Text(&'a str),
    Float(f64),
    Unsigned(u128),
    Signed(i128),
}

fn typed_input(case: &Value) -> TypedInput<'_> {
    let input = case["input"].as_str().expect("input must be a string");
    match case
        .get("inputType")
        .and_then(Value::as_str)
        .unwrap_or("string")
    {
        "string" => TypedInput::Text(input),
        // Rust's float parser accepts the same spellings as JavaScript's
        // Number() for every value used in fixtures, including NaN and
        // (-)Infinity.
        "number" => TypedInput::Float(input.parse().expect("number input must parse as f64")),
        "integer" => match input.parse::<u128>() {
            Ok(v) => TypedInput::Unsigned(v),
            Err(_) => TypedInput::Signed(input.parse().expect("integer input must fit in i128")),
        },
        other => panic!("unknown inputType {other}"),
    }
}

fn error(e: ConversionError) -> Value {
    json!({ "error": e.code() })
}

fn words_result(result: Result<String, ConversionError>) -> Value {
    match result {
        Ok(s) => Value::String(s),
        Err(e) => error(e),
    }
}

fn mapping(value: &Value) -> WordMapping {
    WordMapping::new(
        value["en"].as_str().expect("mapping needs en"),
        value["ne"].as_str().expect("mapping needs ne"),
    )
}

/// Builds a `ConverterConfig` from fixture JSON. Invalid custom mappings are
/// reported the way the specification describes.
fn config(json: Option<&Value>) -> Result<ConverterConfig, ConversionError> {
    let mut config = ConverterConfig::default();
    let Some(json) = json.and_then(Value::as_object) else {
        return Ok(config);
    };
    let text = |key: &str| {
        json.get(key)
            .map(|v| v.as_str().expect("string option").to_owned())
    };
    let flag = |key: &str| json.get(key).map(|v| v.as_bool().expect("boolean option"));

    if let Some(lang) = json.get("lang") {
        config.lang = Some(
            lang.as_str()
                .expect("lang")
                .parse::<Language>()
                .expect("lang"),
        );
    }
    config.is_currency = flag("isCurrency").unwrap_or(false);
    config.currency = text("currency");
    config.include_decimal = flag("includeDecimal").unwrap_or(true);
    config.decimal_suffix = text("decimalSuffix");
    config.currency_decimal_suffix = text("currencyDecimalSuffix");
    config.individual_decimal_digits = flag("individualDecimalDigits");
    config.pad_decimal_digits = flag("padDecimalDigits").unwrap_or(false);

    if let Some(units) = json.get("units").and_then(Value::as_object) {
        let mut custom = CustomUnits::new();
        for (key, value) in units {
            let number: u8 = key
                .parse()
                .map_err(|_| ConversionError::InvalidCustomMapping)?;
            custom.insert(number, mapping(value))?;
        }
        config.units = custom;
    }
    if let Some(scales) = json.get("scales").and_then(Value::as_object) {
        let mut custom = CustomScales::new();
        for (key, value) in scales {
            let exponent: u32 = key
                .parse()
                .map_err(|_| ConversionError::InvalidCustomMapping)?;
            let scale =
                Scale::from_exponent(exponent).ok_or(ConversionError::InvalidCustomMapping)?;
            custom.insert(scale, mapping(value));
        }
        config.scales = custom;
    }
    Ok(config)
}

fn apply<R>(input: &TypedInput<'_>, f: impl Fn(&dyn NumericRef) -> R) -> R {
    match input {
        TypedInput::Text(s) => f(&Holder(*s)),
        TypedInput::Float(v) => f(&Holder(*v)),
        TypedInput::Unsigned(v) => f(&Holder(*v)),
        TypedInput::Signed(v) => f(&Holder(*v)),
    }
}

/// Dispatches the library functions over a type-erased input.
trait NumericRef {
    fn words_ne(&self, config: &ConverterConfig) -> Result<String, ConversionError>;
    fn words_en(&self, config: &ConverterConfig) -> Result<String, ConversionError>;
    fn to_unicode(&self) -> Result<String, ConversionError>;
    fn is_valid(&self) -> bool;
}

struct Holder<T>(T);

impl<T: Numeric + Copy> NumericRef for Holder<T> {
    fn words_ne(&self, config: &ConverterConfig) -> Result<String, ConversionError> {
        digit_to_nepali_words(self.0, config)
    }
    fn words_en(&self, config: &ConverterConfig) -> Result<String, ConversionError> {
        digit_to_english_words(self.0, config)
    }
    fn to_unicode(&self) -> Result<String, ConversionError> {
        english_to_unicode_number(self.0)
    }
    fn is_valid(&self) -> bool {
        is_valid_number(self.0)
    }
}

/// Evaluates one case. For `words` the result is `{ "ne": …, "en": … }`;
/// otherwise it is the function's value or `{ "error": code }`.
pub fn evaluate(case: &Value) -> Value {
    let input = typed_input(case);
    match case
        .get("function")
        .and_then(Value::as_str)
        .unwrap_or("words")
    {
        "words" => match config(case.get("config")) {
            Ok(config) => {
                let mut out = Map::new();
                out.insert(
                    "ne".into(),
                    words_result(apply(&input, |n| n.words_ne(&config))),
                );
                out.insert(
                    "en".into(),
                    words_result(apply(&input, |n| n.words_en(&config))),
                );
                Value::Object(out)
            }
            Err(e) => json!({ "ne": error(e), "en": error(e) }),
        },
        "englishToUnicodeNumber" => words_result(apply(&input, |n| n.to_unicode())),
        "unicodeToEnglishDigits" => {
            words_result(unicode_to_english_digits(case["input"].as_str().unwrap()))
        }
        "unicodeToEnglishNumber" => {
            match unicode_to_english_number(case["input"].as_str().unwrap()) {
                Ok(v) => Value::String(v.to_string()),
                Err(e) => error(e),
            }
        }
        "isValidNumber" => Value::Bool(apply(&input, |n| n.is_valid())),
        other => panic!("unknown function {other}"),
    }
}
