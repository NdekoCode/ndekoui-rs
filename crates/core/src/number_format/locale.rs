#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberLocale {
    En,
    #[default]
    EnUs,
    EnIe,
}

impl NumberLocale {
    pub const ALL: [NumberLocale; 3] = [NumberLocale::En, NumberLocale::EnUs, NumberLocale::EnIe];

    pub const fn tag(self) -> &'static str {
        match self {
            NumberLocale::En => "en",
            NumberLocale::EnUs => "en-US",
            NumberLocale::EnIe => "en-IE",
        }
    }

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Currency {
    Usd,
    Eur,
}

impl Currency {
    pub const ALL: [Currency; 2] = [Currency::Eur, Currency::Usd];

    pub const fn code(self) -> &'static str {
        match self {
            Currency::Usd => "USD",
            Currency::Eur => "EUR",
        }
    }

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

    pub const fn digits(self) -> u8 {
        match self {
            Currency::Usd => 2,
            Currency::Eur => 2,
        }
    }

    pub(super) const fn symbol_in(self, locale: NumberLocale) -> &'static str {
        match (self, locale) {
            (Currency::Usd, NumberLocale::EnIe) => "US$",
            (Currency::Usd, _) => "$",
            (Currency::Eur, _) => "€",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeasureUnit {
    Gigabyte,
    Percent,
}

impl MeasureUnit {
    pub const fn short_name(self) -> &'static str {
        match self {
            MeasureUnit::Gigabyte => "GB",
            MeasureUnit::Percent => "%",
        }
    }

    pub const fn is_spaced(self) -> bool {
        match self {
            MeasureUnit::Gigabyte => true,
            MeasureUnit::Percent => false,
        }
    }
}

pub(super) const UNIT_SPACE: &str = " ";
pub(super) const DECIMAL_SEPARATOR: &str = ".";
pub(super) const GROUP_SEPARATOR: &str = ",";
pub(super) const MINUS_SIGN: &str = "-";
pub(super) const PLUS_SIGN: &str = "+";
pub(super) const PERCENT_SIGN: &str = "%";
pub(super) const NOT_A_NUMBER: &str = "NaN";
pub(super) const INFINITY: &str = "∞";
pub(super) const ACCOUNTING_OPEN: &str = "(";
pub(super) const ACCOUNTING_CLOSE: &str = ")";

const FIRST_COMPACT_MAGNITUDE: i32 = 3;
const LAST_COMPACT_EXPONENT: i32 = 12;
const MAGNITUDES_PER_SUFFIX: i32 = 3;

pub(super) fn compact_exponent_of(magnitude: i32) -> i32 {
    let is_below_first = magnitude < FIRST_COMPACT_MAGNITUDE;
    if is_below_first {
        return 0;
    }
    let suffix_index = magnitude / MAGNITUDES_PER_SUFFIX;
    let exponent = suffix_index * MAGNITUDES_PER_SUFFIX;
    exponent.min(LAST_COMPACT_EXPONENT)
}

pub(super) fn compact_suffix_of(exponent: i32) -> Option<&'static str> {
    match exponent {
        3 => Some("K"),
        6 => Some("M"),
        9 => Some("B"),
        12 => Some("T"),
        _ => None,
    }
}
