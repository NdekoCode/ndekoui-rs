//! The validators of tailwind-merge: each one tells whether what remains of
//! a class, once the class map has walked its prefixes, is a value the group
//! takes. Each regular expression of tailwind-merge is written out as string
//! checks that accept the same texts.

/// A validator of tailwind-merge, named as there without its `is`.
#[derive(Clone, Copy)]
pub enum Validator {
    Any,
    AnyNonArbitrary,
    ArbitraryFamilyName,
    ArbitraryImage,
    ArbitraryLength,
    ArbitraryNumber,
    ArbitraryPosition,
    ArbitraryShadow,
    ArbitrarySize,
    ArbitraryValue,
    ArbitraryVariable,
    ArbitraryVariableFamilyName,
    ArbitraryVariableImage,
    ArbitraryVariableLength,
    ArbitraryVariablePosition,
    ArbitraryVariableShadow,
    ArbitraryVariableSize,
    ArbitraryVariableWeight,
    ArbitraryWeight,
    Fraction,
    Integer,
    NamedContainerQuery,
    Number,
    Percent,
    TshirtSize,
}

impl Validator {
    pub fn accepts(self, value: &str) -> bool {
        match self {
            Self::Any => true,
            Self::AnyNonArbitrary => is_any_non_arbitrary(value),
            Self::ArbitraryFamilyName => arbitrary_value(value, is_family_name_label, never),
            Self::ArbitraryImage => arbitrary_value(value, is_image_label, is_image),
            Self::ArbitraryLength => arbitrary_value(value, is_length_label, is_length_only),
            Self::ArbitraryNumber => arbitrary_value(value, is_number_label, is_number),
            Self::ArbitraryPosition => arbitrary_value(value, is_position_label, never),
            Self::ArbitraryShadow => arbitrary_value(value, is_shadow_label, is_shadow),
            Self::ArbitrarySize => arbitrary_value(value, is_size_label, never),
            Self::ArbitraryValue => is_arbitrary_value(value),
            Self::ArbitraryVariable => is_arbitrary_variable(value),
            Self::ArbitraryVariableFamilyName => {
                arbitrary_variable(value, is_family_name_label, false)
            }
            Self::ArbitraryVariableImage => arbitrary_variable(value, is_image_label, false),
            Self::ArbitraryVariableLength => arbitrary_variable(value, is_length_label, false),
            Self::ArbitraryVariablePosition => arbitrary_variable(value, is_position_label, false),
            Self::ArbitraryVariableShadow => arbitrary_variable(value, is_shadow_label, true),
            Self::ArbitraryVariableSize => arbitrary_variable(value, is_size_label, false),
            Self::ArbitraryVariableWeight => arbitrary_variable(value, is_weight_label, true),
            Self::ArbitraryWeight => arbitrary_value(value, is_weight_label, any),
            Self::Fraction => is_fraction(value),
            Self::Integer => is_integer(value),
            Self::NamedContainerQuery => is_named_container_query(value),
            Self::Number => is_number(value),
            Self::Percent => is_percent(value),
            Self::TshirtSize => is_tshirt_size(value),
        }
    }
}

/// What JavaScript's `\s` and `trim` count as white space.
pub fn is_js_whitespace(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// The characters JavaScript's `.` does not match.
fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// JavaScript's `\w`, without the `u` flag.
fn is_word_character(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

fn is_label_character(character: char) -> bool {
    let is_word = is_word_character(character);
    let is_dash = character == '-';
    is_word || is_dash
}

fn any(_: &str) -> bool {
    true
}

fn never(_: &str) -> bool {
    false
}

/// What tailwind-merge's patterns `^\[(?:(\w[\w-]*):)?(.+)\]$` and
/// `^\((?:(\w[\w-]*):)?(.+)\)$` capture: the label before a colon, when
/// there is one, and the value.
struct Arbitrary<'a> {
    label: Option<&'a str>,
    value: &'a str,
}

fn arbitrary_in(text: &str, opening: char, closing: char) -> Option<Arbitrary<'_>> {
    let opened = text.strip_prefix(opening)?;
    let inner = opened.strip_suffix(closing)?;
    let is_empty = inner.is_empty();
    let has_line_terminator = inner.contains(is_line_terminator);
    let is_refused = is_empty || has_line_terminator;
    if is_refused {
        return None;
    }
    let labelled = labelled_value(inner);
    let arbitrary = match labelled {
        Some((label, value)) => Arbitrary {
            label: Some(label),
            value,
        },
        None => Arbitrary {
            label: None,
            value: inner,
        },
    };
    Some(arbitrary)
}

/// `label:value`, where the label is a word character, then word characters
/// and dashes. The value cannot be empty: the pattern then reads the whole
/// text as the value.
fn labelled_value(inner: &str) -> Option<(&str, &str)> {
    let first = inner.chars().next()?;
    let starts_with_word = is_word_character(first);
    if !starts_with_word {
        return None;
    }
    let label_end = inner.find(|character| !is_label_character(character));
    let label_length = label_end.unwrap_or(inner.len());
    let label = &inner[..label_length];
    let after_label = &inner[label_length..];
    let value = after_label.strip_prefix(':')?;
    if value.is_empty() {
        return None;
    }
    Some((label, value))
}

fn arbitrary_value(
    value: &str,
    accepts_label: fn(&str) -> bool,
    accepts_value: fn(&str) -> bool,
) -> bool {
    let Some(arbitrary) = arbitrary_in(value, '[', ']') else {
        return false;
    };
    match arbitrary.label {
        Some(label) => accepts_label(label),
        None => accepts_value(arbitrary.value),
    }
}

fn arbitrary_variable(
    value: &str,
    accepts_label: fn(&str) -> bool,
    accepts_no_label: bool,
) -> bool {
    let Some(arbitrary) = arbitrary_in(value, '(', ')') else {
        return false;
    };
    match arbitrary.label {
        Some(label) => accepts_label(label),
        None => accepts_no_label,
    }
}

fn is_arbitrary_value(value: &str) -> bool {
    let arbitrary = arbitrary_in(value, '[', ']');
    arbitrary.is_some()
}

fn is_arbitrary_variable(value: &str) -> bool {
    let arbitrary = arbitrary_in(value, '(', ')');
    arbitrary.is_some()
}

fn is_any_non_arbitrary(value: &str) -> bool {
    let is_value = is_arbitrary_value(value);
    let is_variable = is_arbitrary_variable(value);
    !is_value && !is_variable
}

fn is_position_label(label: &str) -> bool {
    matches!(label, "position" | "percentage")
}

fn is_image_label(label: &str) -> bool {
    matches!(label, "image" | "url")
}

fn is_size_label(label: &str) -> bool {
    matches!(label, "length" | "size" | "bg-size")
}

fn is_length_label(label: &str) -> bool {
    label == "length"
}

fn is_number_label(label: &str) -> bool {
    label == "number"
}

fn is_family_name_label(label: &str) -> bool {
    label == "family-name"
}

fn is_weight_label(label: &str) -> bool {
    matches!(label, "number" | "weight")
}

fn is_shadow_label(label: &str) -> bool {
    label == "shadow"
}

/// What JavaScript's `Number(text)` gives, as far as the validators look.
#[derive(PartialEq, Eq)]
enum NumberKind {
    NotANumber,
    Integer,
    Fraction,
    Infinite,
}

fn is_number(value: &str) -> bool {
    let has_text = !value.is_empty();
    let kind = number_kind(value);
    let is_numeric = kind != NumberKind::NotANumber;
    has_text && is_numeric
}

fn is_integer(value: &str) -> bool {
    let has_text = !value.is_empty();
    let kind = number_kind(value);
    let is_whole = kind == NumberKind::Integer;
    has_text && is_whole
}

fn is_percent(value: &str) -> bool {
    let Some(number) = value.strip_suffix('%') else {
        return false;
    };
    is_number(number)
}

/// JavaScript's StringToNumber: white space around, then nothing (0), a
/// `0b`, `0o` or `0x` integer without a sign, or a decimal number or
/// `Infinity` with an optional sign.
fn number_kind(text: &str) -> NumberKind {
    let trimmed = text.trim_matches(is_js_whitespace);
    if trimmed.is_empty() {
        return NumberKind::Integer;
    }
    let non_decimal = non_decimal_kind(trimmed);
    if let Some(kind) = non_decimal {
        return kind;
    }
    decimal_kind(trimmed)
}

fn non_decimal_kind(text: &str) -> Option<NumberKind> {
    let radix = radix_of(text)?;
    let digits = &text[2..];
    let has_digits = !digits.is_empty();
    let all_in_radix = digits.chars().all(|character| character.is_digit(radix));
    let is_literal = has_digits && all_in_radix;
    if !is_literal {
        return Some(NumberKind::NotANumber);
    }
    let fits = fits_a_double(digits, radix);
    if fits {
        return Some(NumberKind::Integer);
    }
    Some(NumberKind::Infinite)
}

fn radix_of(text: &str) -> Option<u32> {
    let mut characters = text.chars();
    let first = characters.next()?;
    if first != '0' {
        return None;
    }
    let marker = characters.next()?;
    match marker {
        'b' | 'B' => Some(2),
        'o' | 'O' => Some(8),
        'x' | 'X' => Some(16),
        _ => None,
    }
}

/// Whether an integer written in base 2, 8 or 16 stays below the point from
/// which a double rounds to infinity, 2^1024 - 2^970: 1024 bits whose first
/// 54 are ones.
fn fits_a_double(digits: &str, radix: u32) -> bool {
    let bits_per_digit = radix.trailing_zeros();
    let mut bit_length = 0_usize;
    let mut leading_ones = 0_usize;
    let mut is_in_leading_ones = true;
    for character in digits.chars() {
        let digit = character.to_digit(radix).unwrap_or(0);
        for shift in (0..bits_per_digit).rev() {
            let shifted = digit >> shift;
            let is_one = shifted & 1 == 1;
            let is_leading_zero = bit_length == 0 && !is_one;
            if is_leading_zero {
                continue;
            }
            bit_length += 1;
            if !is_one {
                is_in_leading_ones = false;
            }
            if is_in_leading_ones {
                leading_ones += 1;
            }
        }
    }
    if bit_length != 1024 {
        return bit_length < 1024;
    }
    leading_ones < 54
}

fn decimal_kind(text: &str) -> NumberKind {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if unsigned == "Infinity" {
        return NumberKind::Infinite;
    }
    let is_literal = is_unsigned_decimal(unsigned);
    if !is_literal {
        return NumberKind::NotANumber;
    }
    let Ok(number) = text.parse::<f64>() else {
        return NumberKind::NotANumber;
    };
    if number.is_infinite() {
        return NumberKind::Infinite;
    }
    let fraction = number.fract();
    if fraction == 0.0 {
        return NumberKind::Integer;
    }
    NumberKind::Fraction
}

/// JavaScript's StrUnsignedDecimalLiteral, `Infinity` aside: `1`, `1.`,
/// `1.5`, `.5`, each with an optional exponent such as `e-3`.
fn is_unsigned_decimal(text: &str) -> bool {
    let bytes = text.as_bytes();
    let whole_digits = digit_run(bytes, 0);
    let mut index = whole_digits;
    let mut decimal_digits = 0;
    let has_dot = bytes.get(index) == Some(&b'.');
    if has_dot {
        index += 1;
        decimal_digits = digit_run(bytes, index);
        index += decimal_digits;
    }
    let has_whole_digits = whole_digits > 0;
    let has_decimal_digits = decimal_digits > 0;
    let has_digits = has_whole_digits || has_decimal_digits;
    if !has_digits {
        return false;
    }
    let marker = bytes.get(index);
    let has_exponent = matches!(marker, Some(b'e' | b'E'));
    if has_exponent {
        index += 1;
        let sign = bytes.get(index);
        let has_sign = matches!(sign, Some(b'+' | b'-'));
        if has_sign {
            index += 1;
        }
        let exponent_digits = digit_run(bytes, index);
        if exponent_digits == 0 {
            return false;
        }
        index += exponent_digits;
    }
    index == bytes.len()
}

/// How many ASCII digits follow `start`.
fn digit_run(bytes: &[u8], start: usize) -> usize {
    let rest = bytes.get(start..).unwrap_or_default();
    let mut count = 0;
    for byte in rest {
        if !byte.is_ascii_digit() {
            break;
        }
        count += 1;
    }
    count
}

fn letter_run(bytes: &[u8], start: usize) -> usize {
    let rest = bytes.get(start..).unwrap_or_default();
    let mut count = 0;
    for byte in rest {
        if !byte.is_ascii_lowercase() {
            break;
        }
        count += 1;
    }
    count
}

/// `\d+(?:\.\d+)?`
fn is_plain_decimal(text: &str) -> bool {
    let (whole, decimals) = match text.split_once('.') {
        Some((whole, decimals)) => (whole, Some(decimals)),
        None => (text, None),
    };
    let is_whole = is_digits(whole);
    let has_valid_decimals = decimals.is_none_or(is_digits);
    is_whole && has_valid_decimals
}

fn is_digits(text: &str) -> bool {
    let has_text = !text.is_empty();
    let all_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    has_text && all_digits
}

/// `^\d+(?:\.\d+)?\/\d+(?:\.\d+)?$`
fn is_fraction(value: &str) -> bool {
    let Some((numerator, denominator)) = value.split_once('/') else {
        return false;
    };
    let is_numerator = is_plain_decimal(numerator);
    let is_denominator = is_plain_decimal(denominator);
    is_numerator && is_denominator
}

const TSHIRT_SIZES: [&str; 5] = ["xs", "sm", "md", "lg", "xl"];

/// `^(\d+(\.\d+)?)?(xs|sm|md|lg|xl)$`
fn is_tshirt_size(value: &str) -> bool {
    for size in TSHIRT_SIZES {
        let Some(number) = value.strip_suffix(size) else {
            continue;
        };
        let has_no_number = number.is_empty();
        let is_number = is_plain_decimal(number);
        return has_no_number || is_number;
    }
    false
}

/// The units of `\d+(%|px|r?em|[sdl]?v([hwib]|min|max)|pt|pc|in|cm|mm|cap|ch|ex|r?lh|cq(w|h|i|b|min|max))`.
const LENGTH_UNITS: [&str; 44] = [
    "%", "px", "em", "rem", "vh", "vw", "vi", "vb", "vmin", "vmax", "svh", "svw", "svi", "svb",
    "svmin", "svmax", "dvh", "dvw", "dvi", "dvb", "dvmin", "dvmax", "lvh", "lvw", "lvi", "lvb",
    "lvmin", "lvmax", "pt", "pc", "in", "cm", "mm", "cap", "ch", "ex", "lh", "rlh", "cqw", "cqh",
    "cqi", "cqb", "cqmin", "cqmax",
];

const MATH_FUNCTIONS: [&str; 4] = ["calc", "min", "max", "clamp"];

const COLOR_FUNCTIONS: [&str; 12] = [
    "rgb",
    "rgba",
    "hsl",
    "hsla",
    "hwb",
    "lab",
    "lch",
    "oklab",
    "oklch",
    "color-mix",
    "color",
    "light-dark",
];

const IMAGE_FUNCTIONS: [&str; 11] = [
    "url",
    "image",
    "image-set",
    "cross-fade",
    "element",
    "linear-gradient",
    "radial-gradient",
    "conic-gradient",
    "repeating-linear-gradient",
    "repeating-radial-gradient",
    "repeating-conic-gradient",
];

/// A length, unless it is a color function: `hsl(0 0% 0%)` holds a
/// percentage but is a color.
fn is_length_only(value: &str) -> bool {
    let is_length = is_length(value);
    let is_color = is_function_call(value, &COLOR_FUNCTIONS);
    is_length && !is_color
}

/// tailwind-merge's `lengthUnitRegex`, which looks anywhere in the value: a
/// number with a unit, a math function, or `0` alone.
fn is_length(value: &str) -> bool {
    let has_unit = has_number_with_unit(value);
    let has_math = has_math_function(value);
    let is_zero = value == "0";
    has_unit || has_math || is_zero
}

fn has_number_with_unit(value: &str) -> bool {
    for (index, byte) in value.bytes().enumerate() {
        if !byte.is_ascii_digit() {
            continue;
        }
        let after_digit = &value[index + 1..];
        let mut units = LENGTH_UNITS.iter();
        let has_unit = units.any(|unit| after_digit.starts_with(unit));
        if has_unit {
            return true;
        }
    }
    false
}

/// `\b(calc|min|max|clamp)\(.+\)`, anywhere in the value.
fn has_math_function(value: &str) -> bool {
    for name in MATH_FUNCTIONS {
        for (start, _) in value.match_indices(name) {
            let before = value[..start].chars().next_back();
            let follows_word = before.is_some_and(is_word_character);
            if follows_word {
                continue;
            }
            let after_name = &value[start + name.len()..];
            let Some(arguments) = after_name.strip_prefix('(') else {
                continue;
            };
            let closes = closes_after_a_character(arguments);
            if closes {
                return true;
            }
        }
    }
    false
}

/// `.+\)`: a character, then a `)`, all on one line.
fn closes_after_a_character(text: &str) -> bool {
    let line_end = text.find(is_line_terminator);
    let line_length = line_end.unwrap_or(text.len());
    let line = &text[..line_length];
    let mut characters = line.chars();
    let first = characters.next();
    let rest = characters.as_str();
    let has_first = first.is_some();
    let has_closing = rest.contains(')');
    has_first && has_closing
}

/// `^(name|...)\(.+\)$`
fn is_function_call(value: &str, names: &[&str]) -> bool {
    for name in names {
        let Some(after_name) = value.strip_prefix(name) else {
            continue;
        };
        let Some(arguments) = after_name.strip_prefix('(') else {
            continue;
        };
        let Some(inside) = arguments.strip_suffix(')') else {
            continue;
        };
        let has_content = !inside.is_empty();
        let has_line_terminator = inside.contains(is_line_terminator);
        let is_call = has_content && !has_line_terminator;
        if is_call {
            return true;
        }
    }
    false
}

fn is_image(value: &str) -> bool {
    is_function_call(value, &IMAGE_FUNCTIONS)
}

/// `^(inset_)?-?((\d+)?\.?(\d+)[a-z]+|0)_-?((\d+)?\.?(\d+)[a-z]+|0)`: two
/// offsets joined by `_`, with anything after them.
fn is_shadow(value: &str) -> bool {
    let offsets = value.strip_prefix("inset_").unwrap_or(value);
    let bytes = offsets.as_bytes();
    let first_ends = offset_ends(bytes, 0);
    for end in first_ends {
        let is_joined = bytes.get(end) == Some(&b'_');
        if !is_joined {
            continue;
        }
        let second_ends = offset_ends(bytes, end + 1);
        let has_second = !second_ends.is_empty();
        if has_second {
            return true;
        }
    }
    false
}

/// Where `-?((\d+)?\.?(\d+)[a-z]+|0)` can end when it starts at `start` and
/// a `_` may follow: after the whole run of letters of a number with a unit,
/// or after a bare `0`.
fn offset_ends(bytes: &[u8], start: usize) -> Vec<usize> {
    let mut index = start;
    let has_minus = bytes.get(index) == Some(&b'-');
    if has_minus {
        index += 1;
    }
    let mut ends = Vec::new();
    let number_end = number_end(bytes, index);
    if let Some(number_end) = number_end {
        let letters = letter_run(bytes, number_end);
        if letters > 0 {
            ends.push(number_end + letters);
        }
    }
    let is_zero = bytes.get(index) == Some(&b'0');
    if is_zero {
        ends.push(index + 1);
    }
    ends
}

/// The end of `(\d+)?\.?(\d+)` starting at `start`, where a letter must
/// follow: digits, or digits after a dot.
fn number_end(bytes: &[u8], start: usize) -> Option<usize> {
    let whole_digits = digit_run(bytes, start);
    let after_whole = start + whole_digits;
    let has_dot = bytes.get(after_whole) == Some(&b'.');
    if !has_dot {
        if whole_digits == 0 {
            return None;
        }
        return Some(after_whole);
    }
    let decimals_start = after_whole + 1;
    let decimal_digits = digit_run(bytes, decimals_start);
    if decimal_digits == 0 {
        return None;
    }
    Some(decimals_start + decimal_digits)
}

/// `@container/name`, `@container-size/name` or `@container-normal/name`.
fn is_named_container_query(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("@container") else {
        return false;
    };
    let is_named = has_name_after(rest, "/");
    let is_named_size = has_name_after(rest, "-size/");
    let is_named_normal = has_name_after(rest, "-normal/");
    is_named || is_named_size || is_named_normal
}

fn has_name_after(text: &str, prefix: &str) -> bool {
    let name = text.strip_prefix(prefix);
    name.is_some_and(|name| !name.is_empty())
}
