//! Strongly typed conversion settings.

use core::fmt;
use core::str::FromStr;
use std::collections::BTreeMap;

use crate::error::ConversionError;
use crate::mappings::{
    DEFAULT_CURRENCY_DECIMAL_SUFFIX_EN, DEFAULT_CURRENCY_DECIMAL_SUFFIX_NE, DEFAULT_CURRENCY_EN,
    DEFAULT_CURRENCY_NE, DEFAULT_DECIMAL_SUFFIX_EN, DEFAULT_DECIMAL_SUFFIX_NE, NUMBER_WORDS, Scale,
};

/// Output language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Language {
    /// Nepali (नेपाली) words in Devanagari script. Code `ne`.
    #[default]
    Nepali,
    /// English words, still using the South Asian scales (lakh, crore, …).
    /// Code `en`.
    English,
}

impl Language {
    /// The ISO 639-1 code: `"ne"` or `"en"`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Language::Nepali => "ne",
            Language::English => "en",
        }
    }

    /// The default currency and decimal words for this language.
    ///
    /// ```
    /// use digit_to_words_nepali::Language;
    ///
    /// assert_eq!(Language::Nepali.defaults().currency, "रुपैयाँ");
    /// assert_eq!(Language::English.defaults().currency_decimal_suffix, "cents");
    /// ```
    #[must_use]
    pub const fn defaults(self) -> LanguageDefaults {
        match self {
            Language::Nepali => LanguageDefaults {
                currency: DEFAULT_CURRENCY_NE,
                decimal_suffix: DEFAULT_DECIMAL_SUFFIX_NE,
                currency_decimal_suffix: DEFAULT_CURRENCY_DECIMAL_SUFFIX_NE,
            },
            Language::English => LanguageDefaults {
                currency: DEFAULT_CURRENCY_EN,
                decimal_suffix: DEFAULT_DECIMAL_SUFFIX_EN,
                currency_decimal_suffix: DEFAULT_CURRENCY_DECIMAL_SUFFIX_EN,
            },
        }
    }

    /// The built-in word for a number from 0 to 99, or `None` above 99.
    ///
    /// ```
    /// use digit_to_words_nepali::Language;
    ///
    /// assert_eq!(Language::Nepali.number_word(34), Some("चौँतिस"));
    /// assert_eq!(Language::English.number_word(100), None);
    /// ```
    #[must_use]
    pub fn number_word(self, number: u8) -> Option<&'static str> {
        NUMBER_WORDS.get(usize::from(number)).map(|w| match self {
            Language::Nepali => w.ne,
            Language::English => w.en,
        })
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl FromStr for Language {
    type Err = ParseLanguageError;

    /// Parses `"ne"` or `"en"` (ASCII case-insensitive).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("ne") {
            Ok(Language::Nepali)
        } else if s.eq_ignore_ascii_case("en") {
            Ok(Language::English)
        } else {
            Err(ParseLanguageError)
        }
    }
}

/// Error returned when parsing a [`Language`] code other than `ne` or `en`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseLanguageError;

impl fmt::Display for ParseLanguageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("language must be \"ne\" or \"en\"")
    }
}

impl std::error::Error for ParseLanguageError {}

/// Default currency and decimal wording for a [`Language`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct LanguageDefaults {
    /// Currency word placed before the amount, e.g. `रुपैयाँ` or `Dollars`.
    pub currency: &'static str,
    /// Word between the integer and decimal parts, e.g. `दशमलव` or `point`.
    pub decimal_suffix: &'static str,
    /// Word before the decimal part in currency mode, e.g. `पैसा` or `cents`.
    pub currency_decimal_suffix: &'static str,
}

impl Scale {
    /// The built-in name of this scale.
    ///
    /// ```
    /// use digit_to_words_nepali::{Language, Scale};
    ///
    /// assert_eq!(Scale::Crore.name(Language::Nepali), "करोड");
    /// assert_eq!(Scale::Crore.name(Language::English), "crore");
    /// ```
    #[must_use]
    pub const fn name(self, lang: Language) -> &'static str {
        let words = self.words();
        match lang {
            Language::Nepali => words.ne,
            Language::English => words.en,
        }
    }

    /// The scale for a power of ten, if there is one.
    ///
    /// ```
    /// use digit_to_words_nepali::Scale;
    ///
    /// assert_eq!(Scale::from_exponent(5), Some(Scale::Lakh));
    /// assert_eq!(Scale::from_exponent(4), None);
    /// ```
    #[must_use]
    pub fn from_exponent(exponent: u32) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| s.exponent() == exponent)
    }

    /// The scale with exactly this decimal value, if there is one.
    ///
    /// ```
    /// use digit_to_words_nepali::Scale;
    ///
    /// assert_eq!(Scale::from_value("10000000"), Some(Scale::Crore));
    /// assert_eq!(Scale::from_value("1e7"), None);
    /// ```
    #[must_use]
    pub fn from_value(value: &str) -> Option<Scale> {
        Scale::ALL.into_iter().find(|s| s.value() == value)
    }
}

/// A custom word in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct WordMapping {
    /// English word.
    pub en: String,
    /// Nepali word.
    pub ne: String,
}

impl WordMapping {
    /// Creates a mapping from an English and a Nepali word.
    pub fn new(en: impl Into<String>, ne: impl Into<String>) -> Self {
        Self {
            en: en.into(),
            ne: ne.into(),
        }
    }

    /// The word for `lang`.
    #[must_use]
    pub fn get(&self, lang: Language) -> &str {
        match lang {
            Language::Nepali => &self.ne,
            Language::English => &self.en,
        }
    }
}

/// Custom words for numbers 0–99, replacing the built-in ones.
///
/// An empty custom word falls back to the built-in word.
///
/// ```
/// use digit_to_words_nepali::{CustomUnits, WordMapping};
///
/// let mut units = CustomUnits::new();
/// units.insert(5, WordMapping::new("FIVE", "पाँच!"))?;
/// assert!(units.insert(100, WordMapping::new("hundred", "सय")).is_err());
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomUnits {
    words: BTreeMap<u8, WordMapping>,
}

impl CustomUnits {
    /// Creates an empty set of custom unit words.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            words: BTreeMap::new(),
        }
    }

    /// Sets the custom word for `number`, returning the previous one.
    ///
    /// # Errors
    ///
    /// [`ConversionError::InvalidCustomMapping`] if `number` is greater than 99.
    pub fn insert(
        &mut self,
        number: u8,
        mapping: WordMapping,
    ) -> Result<Option<WordMapping>, ConversionError> {
        if number > 99 {
            return Err(ConversionError::InvalidCustomMapping);
        }
        Ok(self.words.insert(number, mapping))
    }

    /// Builder form of [`insert`](Self::insert).
    ///
    /// # Errors
    ///
    /// [`ConversionError::InvalidCustomMapping`] if `number` is greater than 99.
    pub fn with(mut self, number: u8, mapping: WordMapping) -> Result<Self, ConversionError> {
        self.insert(number, mapping)?;
        Ok(self)
    }

    /// The custom word for `number`, if one is set.
    #[must_use]
    pub fn get(&self, number: u8) -> Option<&WordMapping> {
        self.words.get(&number)
    }

    /// Removes and returns the custom word for `number`.
    pub fn remove(&mut self, number: u8) -> Option<WordMapping> {
        self.words.remove(&number)
    }

    /// Number of custom words.
    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// `true` if no custom words are set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Iterates over `(number, mapping)` in ascending order.
    pub fn iter(&self) -> impl Iterator<Item = (u8, &WordMapping)> {
        self.words.iter().map(|(k, v)| (*k, v))
    }
}

/// Custom names for scales, replacing the built-in ones.
///
/// Scales are identified by [`Scale`], never by a numeric value, so every key
/// is valid by construction. An empty custom word falls back to the built-in
/// name.
///
/// ```
/// use digit_to_words_nepali::{CustomScales, Scale, WordMapping};
///
/// let scales = CustomScales::new().with(Scale::Lakh, WordMapping::new("lac", "लाख"));
/// assert_eq!(scales.get(Scale::Lakh).unwrap().en, "lac");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomScales {
    words: BTreeMap<Scale, WordMapping>,
}

impl CustomScales {
    /// Creates an empty set of custom scale names.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            words: BTreeMap::new(),
        }
    }

    /// Sets the custom name for `scale`, returning the previous one.
    pub fn insert(&mut self, scale: Scale, mapping: WordMapping) -> Option<WordMapping> {
        self.words.insert(scale, mapping)
    }

    /// Builder form of [`insert`](Self::insert).
    #[must_use]
    pub fn with(mut self, scale: Scale, mapping: WordMapping) -> Self {
        self.insert(scale, mapping);
        self
    }

    /// The custom name for `scale`, if one is set.
    #[must_use]
    pub fn get(&self, scale: Scale) -> Option<&WordMapping> {
        self.words.get(&scale)
    }

    /// Removes and returns the custom name for `scale`.
    pub fn remove(&mut self, scale: Scale) -> Option<WordMapping> {
        self.words.remove(&scale)
    }

    /// Number of custom names.
    #[must_use]
    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// `true` if no custom names are set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Iterates over `(scale, mapping)` from the smallest scale up.
    pub fn iter(&self) -> impl Iterator<Item = (Scale, &WordMapping)> {
        self.words.iter().map(|(k, v)| (*k, v))
    }
}

impl FromIterator<(Scale, WordMapping)> for CustomScales {
    fn from_iter<I: IntoIterator<Item = (Scale, WordMapping)>>(iter: I) -> Self {
        Self {
            words: iter.into_iter().collect(),
        }
    }
}

/// Settings for [`digit_to_nepali_words`](crate::digit_to_nepali_words) and
/// [`digit_to_english_words`](crate::digit_to_english_words).
///
/// Every field is optional in spirit: [`ConverterConfig::default()`] gives
/// the same output as calling the TypeScript functions without options.
/// Fields left as `None` take the defaults described on each field.
///
/// The struct is `#[non_exhaustive]`, so build it from `default()` and the
/// `with_*` methods, or set its public fields on a mutable value:
///
/// ```
/// use digit_to_words_nepali::{digit_to_nepali_words, ConverterConfig};
///
/// let config = ConverterConfig::default()
///     .with_currency_mode(true)
///     .with_currency("रु.");
/// assert_eq!(digit_to_nepali_words("5.25", &config)?, "रु. पाँच पैसा पच्चिस");
///
/// let mut config = ConverterConfig::default();
/// config.include_decimal = false;
/// assert_eq!(digit_to_nepali_words("5.25", &config)?, "पाँच");
/// # Ok::<(), digit_to_words_nepali::ConversionError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConverterConfig {
    /// Output language. `None` uses the language of the function called.
    pub lang: Option<Language>,
    /// Format as a currency amount. Default `false`.
    pub is_currency: bool,
    /// Currency word placed first in currency mode. `None` uses the language
    /// default; an empty string omits the currency word.
    pub currency: Option<String>,
    /// Speak the decimal part. Default `true`. When `false`, rounding still
    /// carries into the integer (`1.999` → `2`).
    pub include_decimal: bool,
    /// Word between integer and decimal parts. `None` uses the language
    /// default.
    pub decimal_suffix: Option<String>,
    /// Word before the decimal part in currency mode. `None` uses the
    /// language default.
    pub currency_decimal_suffix: Option<String>,
    /// Read decimal digits one by one (`true`) or as a two-digit number
    /// (`false`). `None` means `!is_currency`.
    pub individual_decimal_digits: Option<bool>,
    /// In individual mode, also speak the padding zero of a one-digit
    /// fraction (`1.5` → "…पाँच शून्य"). Default `false`.
    pub pad_decimal_digits: bool,
    /// Custom words for 0–99.
    pub units: CustomUnits,
    /// Custom scale names.
    pub scales: CustomScales,
}

impl Default for ConverterConfig {
    fn default() -> Self {
        Self {
            lang: None,
            is_currency: false,
            currency: None,
            include_decimal: true,
            decimal_suffix: None,
            currency_decimal_suffix: None,
            individual_decimal_digits: None,
            pad_decimal_digits: false,
            units: CustomUnits::new(),
            scales: CustomScales::new(),
        }
    }
}

impl ConverterConfig {
    /// The default configuration; same as [`Default::default`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`lang`](Self::lang).
    #[must_use]
    pub fn with_lang(mut self, lang: Language) -> Self {
        self.lang = Some(lang);
        self
    }

    /// Sets [`is_currency`](Self::is_currency).
    #[must_use]
    pub fn with_currency_mode(mut self, is_currency: bool) -> Self {
        self.is_currency = is_currency;
        self
    }

    /// Sets the [`currency`](Self::currency) word. Pass `""` to omit it.
    #[must_use]
    pub fn with_currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Sets [`include_decimal`](Self::include_decimal).
    #[must_use]
    pub fn with_include_decimal(mut self, include_decimal: bool) -> Self {
        self.include_decimal = include_decimal;
        self
    }

    /// Sets [`decimal_suffix`](Self::decimal_suffix).
    #[must_use]
    pub fn with_decimal_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.decimal_suffix = Some(suffix.into());
        self
    }

    /// Sets [`currency_decimal_suffix`](Self::currency_decimal_suffix).
    #[must_use]
    pub fn with_currency_decimal_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.currency_decimal_suffix = Some(suffix.into());
        self
    }

    /// Sets [`individual_decimal_digits`](Self::individual_decimal_digits).
    #[must_use]
    pub fn with_individual_decimal_digits(mut self, individual: bool) -> Self {
        self.individual_decimal_digits = Some(individual);
        self
    }

    /// Sets [`pad_decimal_digits`](Self::pad_decimal_digits).
    #[must_use]
    pub fn with_pad_decimal_digits(mut self, pad: bool) -> Self {
        self.pad_decimal_digits = pad;
        self
    }

    /// Sets the custom [`units`](Self::units).
    #[must_use]
    pub fn with_units(mut self, units: CustomUnits) -> Self {
        self.units = units;
        self
    }

    /// Sets the custom [`scales`](Self::scales).
    #[must_use]
    pub fn with_scales(mut self, scales: CustomScales) -> Self {
        self.scales = scales;
        self
    }
}

/// A configuration with every default filled in for one call.
#[allow(clippy::struct_excessive_bools)] // mirrors the public options
pub(crate) struct Resolved<'a> {
    pub(crate) lang: Language,
    pub(crate) is_currency: bool,
    pub(crate) currency: &'a str,
    pub(crate) include_decimal: bool,
    pub(crate) decimal_suffix: &'a str,
    pub(crate) currency_decimal_suffix: &'a str,
    pub(crate) individual_decimal_digits: bool,
    pub(crate) pad_decimal_digits: bool,
    pub(crate) units: &'a CustomUnits,
    pub(crate) scales: &'a CustomScales,
}

impl<'a> Resolved<'a> {
    /// `lang` is the output language; `defaults` is the language whose
    /// currency and decimal words fill unset options (see the specification,
    /// "Which language's defaults apply").
    pub(crate) fn new(config: &'a ConverterConfig, lang: Language, defaults: Language) -> Self {
        let d = defaults.defaults();
        Self {
            lang,
            is_currency: config.is_currency,
            currency: config.currency.as_deref().unwrap_or(d.currency),
            include_decimal: config.include_decimal,
            decimal_suffix: config.decimal_suffix.as_deref().unwrap_or(d.decimal_suffix),
            currency_decimal_suffix: config
                .currency_decimal_suffix
                .as_deref()
                .unwrap_or(d.currency_decimal_suffix),
            individual_decimal_digits: config
                .individual_decimal_digits
                .unwrap_or(!config.is_currency),
            pad_decimal_digits: config.pad_decimal_digits,
            units: &config.units,
            scales: &config.scales,
        }
    }

    /// The word for 0–99, honouring a non-empty custom unit.
    pub(crate) fn unit(&self, number: u8) -> Word<'a> {
        if !self.units.is_empty() {
            if let Some(word) = self.units.get(number).map(|m| m.get(self.lang)) {
                if !word.is_empty() {
                    return Word::Custom(word);
                }
            }
        }
        let words = &NUMBER_WORDS[usize::from(number)];
        Word::Builtin(match self.lang {
            Language::Nepali => words.ne,
            Language::English => words.en,
        })
    }

    /// The name of a scale, honouring a non-empty custom name.
    pub(crate) fn scale(&self, scale: Scale) -> Word<'a> {
        if !self.scales.is_empty() {
            if let Some(word) = self.scales.get(scale).map(|m| m.get(self.lang)) {
                if !word.is_empty() {
                    return Word::Custom(word);
                }
            }
        }
        Word::Builtin(scale.name(self.lang))
    }
}

/// A word to emit. Built-in words are known to be non-empty, trimmed and
/// singly spaced (the generator checks this), so they skip normalisation.
#[derive(Clone, Copy)]
pub(crate) enum Word<'a> {
    Builtin(&'static str),
    Custom(&'a str),
}
