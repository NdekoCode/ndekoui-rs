mod decimal;
mod locale;

use std::fmt;

use self::decimal::Decimal;
use self::locale::{
    ACCOUNTING_CLOSE, ACCOUNTING_OPEN, DECIMAL_SEPARATOR, GROUP_SEPARATOR, INFINITY, MINUS_SIGN,
    NOT_A_NUMBER, PERCENT_SIGN, PLUS_SIGN, UNIT_SPACE, compact_exponent_of, compact_suffix_of,
};
pub use self::locale::{Currency, MeasureUnit, NumberLocale};

const FEWEST_INTEGER_DIGITS: u8 = 1;
const MOST_INTEGER_DIGITS: u8 = 21;
const MOST_FRACTION_DIGITS: u8 = 100;
const DECIMAL_MAXIMUM_FRACTION_DIGITS: u8 = 3;
const PERCENT_SHIFT: i32 = 2;
const COMPACT_SIGNIFICANT_DIGITS: i32 = 2;
const COMPACT_FRACTION_MAGNITUDE: i32 = 0;
const GROUP_SIZE: usize = 3;
const DIGITS_TO_GROUP: usize = 4;
const DIGITS_TO_GROUP_FROM_TWO: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberStyle {
    #[default]
    Decimal,
    Percent,
    Currency(Currency),
    Unit(MeasureUnit),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CurrencySign {
    #[default]
    Standard,
    Accounting,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Notation {
    #[default]
    Standard,
    Compact,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SignDisplay {
    #[default]
    Auto,
    Always,
    ExceptZero,
    Negative,
    Never,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Grouping {
    #[default]
    Auto,
    Always,
    Min2,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NumberFormatOptions {
    pub style: NumberStyle,
    pub currency_sign: CurrencySign,
    pub notation: Notation,
    pub sign_display: SignDisplay,
    pub use_grouping: Grouping,
    pub minimum_integer_digits: Option<u8>,
    pub minimum_fraction_digits: Option<u8>,
    pub maximum_fraction_digits: Option<u8>,
}

impl NumberFormatOptions {
    pub const fn new() -> Self {
        Self {
            style: NumberStyle::Decimal,
            currency_sign: CurrencySign::Standard,
            notation: Notation::Standard,
            sign_display: SignDisplay::Auto,
            use_grouping: Grouping::Auto,
            minimum_integer_digits: None,
            minimum_fraction_digits: None,
            maximum_fraction_digits: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberFormatError {
    MinimumIntegerDigitsOutOfRange(u8),
    FractionDigitsOutOfRange(u8),
    MinimumAboveMaximum { minimum: u8, maximum: u8 },
}

impl fmt::Display for NumberFormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NumberFormatError::MinimumIntegerDigitsOutOfRange(digits) => {
                write!(
                    formatter,
                    "minimumIntegerDigits value {digits} is out of range"
                )
            }
            NumberFormatError::FractionDigitsOutOfRange(digits) => {
                write!(formatter, "fraction digits value {digits} is out of range")
            }
            NumberFormatError::MinimumAboveMaximum { minimum, maximum } => write!(
                formatter,
                "minimumFractionDigits {minimum} is above maximumFractionDigits {maximum}"
            ),
        }
    }
}

impl std::error::Error for NumberFormatError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberPartKind {
    Integer,
    Group,
    Decimal,
    Fraction,
    Currency,
    Literal,
    PercentSign,
    Unit,
    PlusSign,
    MinusSign,
    Compact,
    Nan,
    Infinity,
}

impl NumberPartKind {
    pub const fn name(self) -> &'static str {
        match self {
            NumberPartKind::Integer => "integer",
            NumberPartKind::Group => "group",
            NumberPartKind::Decimal => "decimal",
            NumberPartKind::Fraction => "fraction",
            NumberPartKind::Currency => "currency",
            NumberPartKind::Literal => "literal",
            NumberPartKind::PercentSign => "percentSign",
            NumberPartKind::Unit => "unit",
            NumberPartKind::PlusSign => "plusSign",
            NumberPartKind::MinusSign => "minusSign",
            NumberPartKind::Compact => "compact",
            NumberPartKind::Nan => "nan",
            NumberPartKind::Infinity => "infinity",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NumberPart {
    pub kind: NumberPartKind,
    pub value: String,
}

impl NumberPart {
    fn new(kind: NumberPartKind, value: &str) -> Self {
        Self {
            kind,
            value: value.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Rounding {
    Fraction { minimum: u8, maximum: u8 },
    Compact,
}

struct Rounded {
    decimal: Decimal,
    minimum_fraction_digits: u8,
}

enum Body {
    NotANumber,
    Infinite,
    Finite(FiniteBody),
}

struct FiniteBody {
    integer: String,
    fraction: String,
    exponent: i32,
    is_zero: bool,
}

impl Body {
    fn is_zero(&self) -> bool {
        let Body::Finite(finite) = self else {
            return false;
        };
        finite.is_zero
    }

    fn exponent(&self) -> i32 {
        let Body::Finite(finite) = self else {
            return 0;
        };
        finite.exponent
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Unsigned,
    Plus,
    Minus,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NumberFormat {
    locale: NumberLocale,
    style: NumberStyle,
    currency_sign: CurrencySign,
    notation: Notation,
    sign_display: SignDisplay,
    grouping: Grouping,
    minimum_integer_digits: u8,
    rounding: Rounding,
}

impl NumberFormat {
    pub fn new(
        locale: NumberLocale,
        options: &NumberFormatOptions,
    ) -> Result<Self, NumberFormatError> {
        let minimum_integer_digits = minimum_integer_digits_of(options)?;
        let rounding = rounding_of(options)?;
        let grouping = grouping_of(options);
        let format = Self {
            locale,
            style: options.style,
            currency_sign: options.currency_sign,
            notation: options.notation,
            sign_display: options.sign_display,
            grouping,
            minimum_integer_digits,
            rounding,
        };
        Ok(format)
    }

    /// The format of a plain number, which no option can make invalid.
    pub fn plain(locale: NumberLocale) -> Self {
        let options = NumberFormatOptions::new();
        Self {
            locale,
            style: options.style,
            currency_sign: options.currency_sign,
            notation: options.notation,
            sign_display: options.sign_display,
            grouping: grouping_of(&options),
            minimum_integer_digits: FEWEST_INTEGER_DIGITS,
            rounding: Rounding::Fraction {
                minimum: 0,
                maximum: DECIMAL_MAXIMUM_FRACTION_DIGITS,
            },
        }
    }

    pub fn format(&self, value: f64) -> String {
        let parts = self.format_to_parts(value);
        let mut text = String::new();
        for part in parts {
            text.push_str(&part.value);
        }
        text
    }

    pub fn format_to_parts(&self, value: f64) -> Vec<NumberPart> {
        let body = self.body_of(value);
        let sign = self.sign_of(value, &body);
        let is_bracketed = self.is_bracketed(sign, &body);
        let mut parts = Vec::new();
        push_opening(&mut parts, sign, is_bracketed);
        self.push_currency(&mut parts);
        push_body(&mut parts, &body, self.grouping);
        self.push_percent(&mut parts);
        self.push_unit(&mut parts);
        push_closing(&mut parts, is_bracketed);
        parts
    }

    fn body_of(&self, value: f64) -> Body {
        if value.is_nan() {
            return Body::NotANumber;
        }
        if value.is_infinite() {
            return Body::Infinite;
        }
        let magnitude = Decimal::of_magnitude(value);
        let scaled = self.scaled_for_style(&magnitude);
        let (exponent, rounded) = self.rounded_with_exponent(&scaled);
        let integer_digits = rounded.decimal.integer_text();
        let integer = padded_integer(integer_digits, self.minimum_integer_digits);
        let fraction_digits = rounded.decimal.fraction_text();
        let fraction = padded_fraction(fraction_digits, rounded.minimum_fraction_digits);
        let is_zero = rounded.decimal.is_zero();
        let finite = FiniteBody {
            integer,
            fraction,
            exponent,
            is_zero,
        };
        Body::Finite(finite)
    }

    fn scaled_for_style(&self, magnitude: &Decimal) -> Decimal {
        let is_percent = self.style == NumberStyle::Percent;
        if is_percent {
            return magnitude.shifted(PERCENT_SHIFT);
        }
        magnitude.clone()
    }

    fn rounded_with_exponent(&self, number: &Decimal) -> (i32, Rounded) {
        let is_compact = self.notation == Notation::Compact;
        let is_shortened = is_compact && !number.is_zero();
        if !is_shortened {
            let rounded = self.rounded(number);
            return (0, rounded);
        }
        let magnitude = number.magnitude();
        let exponent = compact_exponent_of(magnitude);
        let shift = -exponent;
        let scaled = number.shifted(shift);
        let rounded = self.rounded(&scaled);
        if rounded.decimal.is_zero() {
            return (exponent, rounded);
        }
        let rounded_magnitude = rounded.decimal.magnitude();
        let expected_magnitude = magnitude - exponent;
        let keeps_magnitude = rounded_magnitude == expected_magnitude;
        if keeps_magnitude {
            return (exponent, rounded);
        }
        let next_magnitude = magnitude + 1;
        let next_exponent = compact_exponent_of(next_magnitude);
        let next_shift = -next_exponent;
        let rescaled = number.shifted(next_shift);
        let rerounded = self.rounded(&rescaled);
        (next_exponent, rerounded)
    }

    fn rounded(&self, number: &Decimal) -> Rounded {
        match self.rounding {
            Rounding::Fraction { minimum, maximum } => {
                let places = i32::from(maximum);
                let last_magnitude = -places;
                let decimal = number.rounded_at(last_magnitude);
                Rounded {
                    decimal,
                    minimum_fraction_digits: minimum,
                }
            }
            Rounding::Compact => compact_rounded(number),
        }
    }

    fn sign_of(&self, value: f64, body: &Body) -> Sign {
        let is_not_a_number = value.is_nan();
        let is_negative = !is_not_a_number && value.is_sign_negative();
        let is_zero = body.is_zero();
        match self.sign_display {
            SignDisplay::Never => Sign::Unsigned,
            SignDisplay::Auto => minus_or(is_negative, Sign::Unsigned),
            SignDisplay::Always => minus_or(is_negative, Sign::Plus),
            SignDisplay::ExceptZero => {
                let is_unsigned = is_not_a_number || is_zero;
                if is_unsigned {
                    return Sign::Unsigned;
                }
                minus_or(is_negative, Sign::Plus)
            }
            SignDisplay::Negative => {
                let is_below_zero = is_negative && !is_zero;
                minus_or(is_below_zero, Sign::Unsigned)
            }
        }
    }

    fn is_bracketed(&self, sign: Sign, body: &Body) -> bool {
        let is_minus = sign == Sign::Minus;
        let is_currency = matches!(self.style, NumberStyle::Currency(_));
        let is_accounting = self.currency_sign == CurrencySign::Accounting;
        let exponent = body.exponent();
        let is_shortened = exponent != 0;
        is_minus && is_currency && is_accounting && !is_shortened
    }

    fn push_currency(&self, parts: &mut Vec<NumberPart>) {
        let NumberStyle::Currency(currency) = self.style else {
            return;
        };
        let symbol = currency.symbol_in(self.locale);
        let part = NumberPart::new(NumberPartKind::Currency, symbol);
        parts.push(part);
    }

    fn push_percent(&self, parts: &mut Vec<NumberPart>) {
        let is_percent = self.style == NumberStyle::Percent;
        if !is_percent {
            return;
        }
        let kind = self.percent_kind();
        let part = NumberPart::new(kind, PERCENT_SIGN);
        parts.push(part);
    }

    fn push_unit(&self, parts: &mut Vec<NumberPart>) {
        let NumberStyle::Unit(unit) = self.style else {
            return;
        };
        if unit.is_spaced() {
            let space = NumberPart::new(NumberPartKind::Literal, UNIT_SPACE);
            parts.push(space);
        }
        let name = NumberPart::new(NumberPartKind::Unit, unit.short_name());
        parts.push(name);
    }

    fn percent_kind(&self) -> NumberPartKind {
        let is_compact = self.notation == Notation::Compact;
        if is_compact {
            return NumberPartKind::Unit;
        }
        NumberPartKind::PercentSign
    }
}

fn push_opening(parts: &mut Vec<NumberPart>, sign: Sign, is_bracketed: bool) {
    if is_bracketed {
        let part = NumberPart::new(NumberPartKind::Literal, ACCOUNTING_OPEN);
        parts.push(part);
        return;
    }
    match sign {
        Sign::Unsigned => {}
        Sign::Plus => {
            let part = NumberPart::new(NumberPartKind::PlusSign, PLUS_SIGN);
            parts.push(part);
        }
        Sign::Minus => {
            let part = NumberPart::new(NumberPartKind::MinusSign, MINUS_SIGN);
            parts.push(part);
        }
    }
}

fn push_closing(parts: &mut Vec<NumberPart>, is_bracketed: bool) {
    if !is_bracketed {
        return;
    }
    let part = NumberPart::new(NumberPartKind::Literal, ACCOUNTING_CLOSE);
    parts.push(part);
}

fn minus_or(is_minus: bool, otherwise: Sign) -> Sign {
    if is_minus {
        return Sign::Minus;
    }
    otherwise
}

fn minimum_integer_digits_of(options: &NumberFormatOptions) -> Result<u8, NumberFormatError> {
    let Some(digits) = options.minimum_integer_digits else {
        return Ok(FEWEST_INTEGER_DIGITS);
    };
    let range = FEWEST_INTEGER_DIGITS..=MOST_INTEGER_DIGITS;
    let is_in_range = range.contains(&digits);
    if !is_in_range {
        return Err(NumberFormatError::MinimumIntegerDigitsOutOfRange(digits));
    }
    Ok(digits)
}

fn rounding_of(options: &NumberFormatOptions) -> Result<Rounding, NumberFormatError> {
    let minimum = options.minimum_fraction_digits;
    let maximum = options.maximum_fraction_digits;
    let has_fraction_digits = minimum.is_some() || maximum.is_some();
    let is_compact = options.notation == Notation::Compact;
    let takes_compact_rounding = is_compact && !has_fraction_digits;
    if takes_compact_rounding {
        return Ok(Rounding::Compact);
    }
    check_fraction_digits(minimum)?;
    check_fraction_digits(maximum)?;
    let (default_minimum, default_maximum) = default_fraction_digits_of(options);
    let rounding = match (minimum, maximum) {
        (None, None) => Rounding::Fraction {
            minimum: default_minimum,
            maximum: default_maximum,
        },
        (None, Some(maximum)) => {
            let minimum = default_minimum.min(maximum);
            Rounding::Fraction { minimum, maximum }
        }
        (Some(minimum), None) => {
            let maximum = default_maximum.max(minimum);
            Rounding::Fraction { minimum, maximum }
        }
        (Some(minimum), Some(maximum)) => {
            if minimum > maximum {
                return Err(NumberFormatError::MinimumAboveMaximum { minimum, maximum });
            }
            Rounding::Fraction { minimum, maximum }
        }
    };
    Ok(rounding)
}

fn check_fraction_digits(digits: Option<u8>) -> Result<(), NumberFormatError> {
    let Some(digits) = digits else {
        return Ok(());
    };
    if digits > MOST_FRACTION_DIGITS {
        return Err(NumberFormatError::FractionDigitsOutOfRange(digits));
    }
    Ok(())
}

fn default_fraction_digits_of(options: &NumberFormatOptions) -> (u8, u8) {
    match (options.style, options.notation) {
        (NumberStyle::Currency(currency), Notation::Standard) => {
            let digits = currency.digits();
            (digits, digits)
        }
        (NumberStyle::Percent, _) => (0, 0),
        _ => (0, DECIMAL_MAXIMUM_FRACTION_DIGITS),
    }
}

fn grouping_of(options: &NumberFormatOptions) -> Grouping {
    let is_compact = options.notation == Notation::Compact;
    let is_locale_grouping = options.use_grouping == Grouping::Auto;
    let groups_from_two = is_compact && is_locale_grouping;
    if groups_from_two {
        return Grouping::Min2;
    }
    options.use_grouping
}

fn compact_rounded(number: &Decimal) -> Rounded {
    let magnitude = number.magnitude();
    let significant_magnitude = magnitude - COMPACT_SIGNIFICANT_DIGITS + 1;
    let rounding_magnitude = significant_magnitude.min(COMPACT_FRACTION_MAGNITUDE);
    let decimal = number.rounded_at(rounding_magnitude);
    Rounded {
        decimal,
        minimum_fraction_digits: 0,
    }
}

fn padded_integer(digits: String, minimum: u8) -> String {
    let minimum_length = usize::from(minimum);
    let length = digits.len();
    let missing = minimum_length.saturating_sub(length);
    let zeros = "0".repeat(missing);
    zeros + &digits
}

fn padded_fraction(digits: String, minimum: u8) -> String {
    let minimum_length = usize::from(minimum);
    let length = digits.len();
    let missing = minimum_length.saturating_sub(length);
    let zeros = "0".repeat(missing);
    digits + &zeros
}

fn push_body(parts: &mut Vec<NumberPart>, body: &Body, grouping: Grouping) {
    match body {
        Body::NotANumber => {
            let part = NumberPart::new(NumberPartKind::Nan, NOT_A_NUMBER);
            parts.push(part);
        }
        Body::Infinite => {
            let part = NumberPart::new(NumberPartKind::Infinity, INFINITY);
            parts.push(part);
        }
        Body::Finite(finite) => push_finite(parts, finite, grouping),
    }
}

fn push_finite(parts: &mut Vec<NumberPart>, finite: &FiniteBody, grouping: Grouping) {
    push_integer(parts, &finite.integer, grouping);
    let has_fraction = !finite.fraction.is_empty();
    if has_fraction {
        let separator = NumberPart::new(NumberPartKind::Decimal, DECIMAL_SEPARATOR);
        parts.push(separator);
        let fraction = NumberPart::new(NumberPartKind::Fraction, &finite.fraction);
        parts.push(fraction);
    }
    let Some(suffix) = compact_suffix_of(finite.exponent) else {
        return;
    };
    let compact = NumberPart::new(NumberPartKind::Compact, suffix);
    parts.push(compact);
}

fn push_integer(parts: &mut Vec<NumberPart>, integer: &str, grouping: Grouping) {
    let groups = groups_of(integer, grouping);
    let mut is_first = true;
    for group in groups {
        if !is_first {
            let separator = NumberPart::new(NumberPartKind::Group, GROUP_SEPARATOR);
            parts.push(separator);
        }
        let digits = NumberPart::new(NumberPartKind::Integer, group);
        parts.push(digits);
        is_first = false;
    }
}

fn groups_of(integer: &str, grouping: Grouping) -> Vec<&str> {
    let length = integer.len();
    let Some(threshold) = group_threshold_of(grouping) else {
        return vec![integer];
    };
    let is_short = length < threshold;
    if is_short {
        return vec![integer];
    }
    let mut groups = Vec::new();
    let mut first_length = length % GROUP_SIZE;
    if first_length == 0 {
        first_length = GROUP_SIZE;
    }
    let (first, mut rest) = integer.split_at(first_length);
    groups.push(first);
    while !rest.is_empty() {
        let (group, remaining) = rest.split_at(GROUP_SIZE);
        groups.push(group);
        rest = remaining;
    }
    groups
}

fn group_threshold_of(grouping: Grouping) -> Option<usize> {
    match grouping {
        Grouping::Auto => Some(DIGITS_TO_GROUP),
        Grouping::Always => Some(DIGITS_TO_GROUP),
        Grouping::Min2 => Some(DIGITS_TO_GROUP_FROM_TWO),
        Grouping::Off => None,
    }
}
