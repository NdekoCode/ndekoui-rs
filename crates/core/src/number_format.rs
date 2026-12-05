//! Numbers written as `Intl.NumberFormat` writes them, part by part, for the
//! locales and options ndekoui's catalogue uses: plain numbers, currencies,
//! percentages and measures in a unit (`15 GB`), the compact notation
//! (`1.2K`), the five ways of showing a sign, digit groups and the
//! accounting form of a negative amount.
//! ndekoui's `MotionNumber` keys its digit slots by these parts, and an item
//! that prints a number writes the same text with them.
//!
//! The options resolve as ECMA-402's `SetNumberFormatDigitOptions` resolves
//! them, a compact number without digit options keeping the more precise of
//! two significant digits and no fraction digit. The digits are the shortest
//! that read back as the double, as JavaScript writes it, and round half
//! away from zero, as ICU rounds them.

mod decimal;
mod locale;

use std::fmt;

use self::decimal::Decimal;
use self::locale::{
    ACCOUNTING_CLOSE, ACCOUNTING_OPEN, DECIMAL_SEPARATOR, GROUP_SEPARATOR, INFINITY, MINUS_SIGN,
    NOT_A_NUMBER, PERCENT_SIGN, PLUS_SIGN, UNIT_SPACE, compact_exponent_of, compact_suffix_of,
};
pub use self::locale::{Currency, MeasureUnit, NumberLocale};

/// The fewest integer digits `minimumIntegerDigits` takes.
const FEWEST_INTEGER_DIGITS: u8 = 1;
/// The most integer digits `minimumIntegerDigits` takes.
const MOST_INTEGER_DIGITS: u8 = 21;
/// The most fraction digits either fraction option takes.
const MOST_FRACTION_DIGITS: u8 = 100;
/// The fraction digits a plain number shows at most by default.
const DECIMAL_MAXIMUM_FRACTION_DIGITS: u8 = 3;
/// How many places a percentage moves the point.
const PERCENT_SHIFT: i32 = 2;
/// The significant digits a compact number keeps at most by default.
const COMPACT_SIGNIFICANT_DIGITS: i32 = 2;
/// The magnitude a compact number rounds to by default when its two
/// significant digits reach past it: the units, with no fraction digit.
const COMPACT_FRACTION_MAGNITUDE: i32 = 0;
/// How many integer digits make a group.
const GROUP_SIZE: usize = 3;
/// How many integer digits a number needs before they group, under `auto`
/// and `always`: English groups from a thousand.
const DIGITS_TO_GROUP: usize = 4;
/// How many integer digits a number needs before they group, under `min2`:
/// from ten thousand.
const DIGITS_TO_GROUP_FROM_TWO: usize = 5;

/// How a number reads, as `style` and `currency` set it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumberStyle {
    /// `decimal`: a plain number.
    #[default]
    Decimal,
    /// `percent`: the number times a hundred, with `%`.
    Percent,
    /// `currency`: an amount, with the currency's symbol.
    Currency(Currency),
    /// `unit`: a measure, with the unit's short name after it.
    Unit(MeasureUnit),
}

/// How a negative amount reads, as `currencySign` sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CurrencySign {
    /// `standard`: `-$5.00`.
    #[default]
    Standard,
    /// `accounting`: `($5.00)`.
    Accounting,
}

/// How large numbers read, as `notation` sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Notation {
    /// `standard`: `1,234,567`.
    #[default]
    Standard,
    /// `compact`, short: `1.2M`.
    Compact,
}

/// When a number shows its sign, as `signDisplay` sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SignDisplay {
    /// `auto`: the minus sign of a negative number, negative zero included.
    #[default]
    Auto,
    /// `always`: a plus sign on every number that is not negative.
    Always,
    /// `exceptZero`: a plus or minus sign, and none on a number that rounds
    /// to zero.
    ExceptZero,
    /// `negative`: the minus sign of a negative number that does not round
    /// to zero.
    Negative,
    /// `never`: no sign.
    Never,
}

/// When integer digits group, as `useGrouping` sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Grouping {
    /// `auto`, the default: as the locale groups, from a thousand in
    /// English, and from ten thousand in the compact notation.
    #[default]
    Auto,
    /// `always`, or `true`: from a thousand.
    Always,
    /// `min2`: from ten thousand.
    Min2,
    /// `false`: never.
    Off,
}

/// The options of `Intl.NumberFormat` that the catalogue uses, with its
/// names in snake_case. An option left at `None`, or at its type's default,
/// takes Intl's default.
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
    /// Every option at its default, for a `const` that sets a few:
    /// `NumberFormatOptions { maximum_fraction_digits: Some(0),
    /// ..NumberFormatOptions::new() }`.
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

/// Options that `Intl.NumberFormat` refuses with a `RangeError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberFormatError {
    /// `minimumIntegerDigits` outside 1 to 21.
    MinimumIntegerDigitsOutOfRange(u8),
    /// A number of fraction digits above 100.
    FractionDigitsOutOfRange(u8),
    /// `minimumFractionDigits` above `maximumFractionDigits`.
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

/// What a part of a written number is, as `formatToParts` types it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberPartKind {
    Integer,
    Group,
    Decimal,
    Fraction,
    Currency,
    Literal,
    PercentSign,
    /// The percent sign of a compact percentage, which Intl types so.
    Unit,
    PlusSign,
    MinusSign,
    Compact,
    Nan,
    Infinity,
}

impl NumberPartKind {
    /// The part's `type` in `formatToParts`, such as `minusSign`.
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

/// One part of a written number, such as the integer digits `234` or the
/// group separator `,`.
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

/// How a number rounds once its options are resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Rounding {
    /// To `maximum` fraction digits, showing at least `minimum`.
    Fraction { minimum: u8, maximum: u8 },
    /// A compact number's own, without digit options: the more precise of
    /// two significant digits and no fraction digit, with no trailing zero.
    Compact,
}

/// A number rounded, with the fraction digits it shows at least.
struct Rounded {
    decimal: Decimal,
    minimum_fraction_digits: u8,
}

/// The number itself, before its sign and its symbols.
enum Body {
    NotANumber,
    Infinite,
    Finite(FiniteBody),
}

struct FiniteBody {
    integer: String,
    fraction: String,
    /// The power of ten the compact notation took out, 3 for `K`.
    exponent: i32,
    is_zero: bool,
}

impl Body {
    /// Whether the number rounds to zero, as the signs read it.
    fn is_zero(&self) -> bool {
        let Body::Finite(finite) = self else {
            return false;
        };
        finite.is_zero
    }

    /// The power of ten the compact notation took out, 0 when it took none.
    fn exponent(&self) -> i32 {
        let Body::Finite(finite) = self else {
            return 0;
        };
        finite.exponent
    }
}

/// The sign a number shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Unsigned,
    Plus,
    Minus,
}

/// A number format: a locale and its options, resolved and checked once,
/// as `new Intl.NumberFormat(locale, options)` makes one.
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
    /// Resolves `options` for `locale`, or names the option that Intl
    /// would refuse with a `RangeError`.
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

    /// The written number, as `format` returns it.
    pub fn format(&self, value: f64) -> String {
        let parts = self.format_to_parts(value);
        let mut text = String::new();
        for part in parts {
            text.push_str(&part.value);
        }
        text
    }

    /// The written number in its parts, as `formatToParts` returns them.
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

    /// The number a percentage writes: a hundred times the value.
    fn scaled_for_style(&self, magnitude: &Decimal) -> Decimal {
        let is_percent = self.style == NumberStyle::Percent;
        if is_percent {
            return magnitude.shifted(PERCENT_SHIFT);
        }
        magnitude.clone()
    }

    /// The number rounded, with the power of ten the compact notation took
    /// out of it, as `ComputeExponent` finds it: when rounding reaches the
    /// next magnitude, as 999,950 does to 1,000K, the number takes the next
    /// suffix, and reads 1M.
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

    /// The sign the number shows, as `GetNumberFormatPattern` picks its
    /// pattern from the rounded number. Negative zero counts as negative
    /// and as zero, and NaN as neither.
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

    /// Whether a negative amount reads in parentheses: in the accounting
    /// form, unless the compact notation shortened it, since a compact
    /// amount (`-$1.2K`) keeps its minus sign.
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

    /// The unit after the number, with the space before it some units
    /// take, as `formatToParts` gives them: a `literal`, then the `unit`.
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

    /// The type of the percent sign: `unit` in the compact notation, as
    /// Intl types it there, and `percentSign` otherwise.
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

/// How the options round, as `SetNumberFormatDigitOptions` resolves the
/// fraction digits.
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

/// The fraction digits shown at least and at most by default: the
/// currency's own for a standard amount, none for a percentage, and up to
/// three otherwise.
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

/// How the integer digits group: under `auto`, a compact number groups
/// from ten thousand, as under `min2`.
fn grouping_of(options: &NumberFormatOptions) -> Grouping {
    let is_compact = options.notation == Notation::Compact;
    let is_locale_grouping = options.use_grouping == Grouping::Auto;
    let groups_from_two = is_compact && is_locale_grouping;
    if groups_from_two {
        return Grouping::Min2;
    }
    options.use_grouping
}

/// A compact number rounded without digit options, as the `morePrecision`
/// rounding type picks between two significant digits and no fraction
/// digit: the one that rounds at the lower magnitude.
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

/// The integer digits, with zeros before them up to `minimum`.
fn padded_integer(digits: String, minimum: u8) -> String {
    let minimum_length = usize::from(minimum);
    let length = digits.len();
    let missing = minimum_length.saturating_sub(length);
    let zeros = "0".repeat(missing);
    zeros + &digits
}

/// The fraction digits, with zeros after them up to `minimum`.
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

/// The integer digits in their groups, each group a part of its own, with
/// a group separator between two.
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

/// The integer digits split in threes from the right, when there are enough
/// of them for `grouping`.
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

/// How many integer digits make them group, or `None` when they never do.
fn group_threshold_of(grouping: Grouping) -> Option<usize> {
    match grouping {
        Grouping::Auto => Some(DIGITS_TO_GROUP),
        Grouping::Always => Some(DIGITS_TO_GROUP),
        Grouping::Min2 => Some(DIGITS_TO_GROUP_FROM_TWO),
        Grouping::Off => None,
    }
}
