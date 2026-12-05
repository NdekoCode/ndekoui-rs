//! What the catalogue's locales write. en, en-US and en-IE share their
//! digits, separators, signs and compact suffixes; they differ only in the
//! dollar's symbol, which en-IE writes `US$`, as CLDR's world English does.

/// A locale a number is written for, as `Intl.NumberFormat`'s first
/// argument names it. Each writes Latin digits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberLocale {
    /// `en`.
    En,
    /// `en-US`, the default of ndekoui's components.
    #[default]
    EnUs,
    /// `en-IE`, which ndekoui's euro amounts use.
    EnIe,
}

impl NumberLocale {
    /// Every locale, in the order of its tag.
    pub const ALL: [NumberLocale; 3] = [NumberLocale::En, NumberLocale::EnUs, NumberLocale::EnIe];

    /// The locale's BCP 47 tag, such as `en-US`.
    pub const fn tag(self) -> &'static str {
        match self {
            NumberLocale::En => "en",
            NumberLocale::EnUs => "en-US",
            NumberLocale::EnIe => "en-IE",
        }
    }

    /// The locale a BCP 47 tag names, in any case, as `Intl` reads it.
    pub fn from_tag(tag: &str) -> Option<Self> {
        for locale in Self::ALL {
            let locale_tag = locale.tag();
            let is_named = locale_tag.eq_ignore_ascii_case(tag);
            if is_named {
                return Some(locale);
            }
        }
        None
    }
}

/// A currency an amount is written in, as `currency` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Currency {
    /// `USD`.
    Usd,
    /// `EUR`.
    Eur,
}

impl Currency {
    /// Every currency, in the order of its code.
    pub const ALL: [Currency; 2] = [Currency::Eur, Currency::Usd];

    /// The ISO 4217 code, such as `USD`.
    pub const fn code(self) -> &'static str {
        match self {
            Currency::Usd => "USD",
            Currency::Eur => "EUR",
        }
    }

    /// The currency an ISO 4217 code names, in any case, as `Intl` reads
    /// it.
    pub fn from_code(code: &str) -> Option<Self> {
        for currency in Self::ALL {
            let currency_code = currency.code();
            let is_named = currency_code.eq_ignore_ascii_case(code);
            if is_named {
                return Some(currency);
            }
        }
        None
    }

    /// The fraction digits an amount shows by default: the currency's minor
    /// unit, two for both.
    pub const fn digits(self) -> u8 {
        match self {
            Currency::Usd => 2,
            Currency::Eur => 2,
        }
    }

    /// The symbol `currencyDisplay: 'symbol'` writes in `locale`.
    pub(super) const fn symbol_in(self, locale: NumberLocale) -> &'static str {
        match (self, locale) {
            (Currency::Usd, NumberLocale::EnIe) => "US$",
            (Currency::Usd, _) => "$",
            (Currency::Eur, _) => "€",
        }
    }
}

/// A unit a number is written in, as `unit` names it under `style:
/// 'unit'`, in its short form, the default `unitDisplay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeasureUnit {
    /// `gigabyte`: `15 GB`.
    Gigabyte,
    /// `percent`: `40%`, the number as it is, not times a hundred.
    Percent,
}

impl MeasureUnit {
    /// The unit's short name in the English locales: `GB`.
    pub const fn short_name(self) -> &'static str {
        match self {
            MeasureUnit::Gigabyte => "GB",
            MeasureUnit::Percent => "%",
        }
    }

    /// Whether a space separates the number from the unit, as in `15 GB`
    /// but not in `40%`.
    pub const fn is_spaced(self) -> bool {
        match self {
            MeasureUnit::Gigabyte => true,
            MeasureUnit::Percent => false,
        }
    }
}

/// What separates the unit from the number, as in `15 GB`.
pub(super) const UNIT_SPACE: &str = " ";
/// What separates the integer digits from the fraction.
pub(super) const DECIMAL_SEPARATOR: &str = ".";
/// What separates two groups of integer digits.
pub(super) const GROUP_SEPARATOR: &str = ",";
pub(super) const MINUS_SIGN: &str = "-";
pub(super) const PLUS_SIGN: &str = "+";
pub(super) const PERCENT_SIGN: &str = "%";
pub(super) const NOT_A_NUMBER: &str = "NaN";
pub(super) const INFINITY: &str = "∞";
/// What opens and closes a negative amount in the accounting form.
pub(super) const ACCOUNTING_OPEN: &str = "(";
pub(super) const ACCOUNTING_CLOSE: &str = ")";

/// The smallest magnitude the compact notation shortens: a thousand.
const FIRST_COMPACT_MAGNITUDE: i32 = 3;
/// The largest power of ten the compact notation takes out: a trillion.
const LAST_COMPACT_EXPONENT: i32 = 12;
/// How many magnitudes share one compact suffix: 1K, 10K and 100K.
const MAGNITUDES_PER_SUFFIX: i32 = 3;

/// The power of ten the compact notation takes out of a number whose first
/// digit stands for `10^magnitude`, as the short patterns of CLDR's English
/// give it: none below a thousand, then `K`, `M`, `B` and `T`, which also
/// takes every larger number.
pub(super) fn compact_exponent_of(magnitude: i32) -> i32 {
    let is_below_first = magnitude < FIRST_COMPACT_MAGNITUDE;
    if is_below_first {
        return 0;
    }
    let suffix_index = magnitude / MAGNITUDES_PER_SUFFIX;
    let exponent = suffix_index * MAGNITUDES_PER_SUFFIX;
    exponent.min(LAST_COMPACT_EXPONENT)
}

/// The suffix of the power of ten the compact notation took out.
pub(super) fn compact_suffix_of(exponent: i32) -> Option<&'static str> {
    match exponent {
        3 => Some("K"),
        6 => Some("M"),
        9 => Some("B"),
        12 => Some("T"),
        _ => None,
    }
}
