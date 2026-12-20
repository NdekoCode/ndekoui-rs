use crate::js::js_number;
use crate::number_format::{
    CurrencySign, Grouping, MeasureUnit, Notation, NumberFormat, NumberFormatOptions, NumberLocale,
    NumberPart, NumberPartKind, NumberStyle, SignDisplay,
};
use crate::scroll_area::parse_float;

const SMALL_STEP: f64 = 0.1;
const LARGE_STEP: f64 = 10.0;
const MIN_SAFE_INTEGER: f64 = -9_007_199_254_740_991.0;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
const MAX_FLOATING_POINT_CLEANUP_DELTA: f64 = 1e-10;
const SAMPLE_FORMAT_NUMBER: f64 = 11111.1;
const BASE_NON_NUMERIC_SYMBOLS: [char; 6] = ['.', ',', '．', '，', '٫', '٬'];
const PERCENTAGES: [char; 4] = ['%', '٪', '％', '﹪'];
const PERMILLE: [char; 2] = ['‰', '؉'];
const PLUS_SIGNS: [char; 3] = ['+', '＋', '﹢'];
const MINUS_SIGNS: [char; 7] = ['-', '−', '－', '‒', '–', '—', '﹣'];
const OTHER_DECIMALS: [char; 2] = ['．', '٫'];
const OTHER_GROUPS: [char; 2] = ['，', '٬'];
const GROUP: char = ',';
const DECIMAL: char = '.';
const SPACE: char = ' ';
const INFINITY_SIGN: char = '∞';
const INFINITY_WORD: &str = "Infinity";
const NAVIGATE_KEYS: [&str; 7] = [
    "Backspace",
    "Delete",
    "ArrowLeft",
    "ArrowRight",
    "Tab",
    "Enter",
    "Escape",
];
const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";
const HOME: &str = "Home";
const END: &str = "End";
const PERCENT_SHIFT: i32 = -2;
const PERMILLE_SHIFT: i32 = -3;
const CLEANUP_FRACTION_DIGITS: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberFieldChangeReason {
    InputChange,
    InputClear,
    InputBlur,
    InputPaste,
    Keyboard,
    IncrementPress,
    DecrementPress,
}

impl NumberFieldChangeReason {
    pub const fn is_input(self) -> bool {
        matches!(
            self,
            NumberFieldChangeReason::InputChange
                | NumberFieldChangeReason::InputClear
                | NumberFieldChangeReason::InputBlur
                | NumberFieldChangeReason::InputPaste
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberFieldKey<'a> {
    pub key: &'a str,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub is_composing: bool,
    pub selection: Option<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberFieldKeyAction {
    Pass,
    Refuse,
    Step(f64),
    Bound(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberFieldBlur {
    Clear,
    Unread,
    Commit(Option<f64>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumberFieldRules {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: f64,
    pub locale: NumberLocale,
    pub format: NumberFormatOptions,
}

impl NumberFieldRules {
    pub fn lowest(&self) -> f64 {
        self.min.unwrap_or(MIN_SAFE_INTEGER)
    }

    pub fn highest(&self) -> f64 {
        self.max.unwrap_or(MAX_SAFE_INTEGER)
    }

    pub fn step_amount(&self, alt: bool, shift: bool) -> f64 {
        if alt {
            return SMALL_STEP;
        }
        if shift {
            return LARGE_STEP;
        }
        self.step
    }

    pub fn is_at_bound(&self, value: Option<f64>, direction: f64) -> bool {
        let Some(current) = value else {
            return false;
        };
        let is_up = direction > 0.0;
        if is_up {
            return current >= self.highest();
        }
        current <= self.lowest()
    }

    pub fn text_of(&self, value: Option<f64>) -> String {
        let Some(number) = value else {
            return String::new();
        };
        let made = NumberFormat::new(self.locale, &self.format);
        let Ok(format) = made else {
            return js_number(number);
        };
        format.format(number)
    }

    pub fn parse(&self, text: &str) -> Option<f64> {
        parse_number(text, self.locale, &self.format)
    }

    pub fn validated(&self, value: Option<f64>, is_step: bool) -> Option<f64> {
        let current = value?;
        let lowest = self.lowest();
        let highest = self.highest();
        let clamped = clamp(current, lowest, highest);
        let has_rounding = self.has_rounding_options();
        let keeps_digits = !is_step && !has_rounding;
        if keeps_digits {
            return Some(clamped);
        }
        let rounded = self.without_float_noise(clamped);
        let held = clamp(rounded, lowest, highest);
        Some(held)
    }

    pub fn blur_of(
        &self,
        text: &str,
        value: Option<f64>,
        had_manual_input: bool,
    ) -> NumberFieldBlur {
        let is_empty = text.trim().is_empty();
        if is_empty {
            return NumberFieldBlur::Clear;
        }
        let Some(parsed) = self.parse(text) else {
            return NumberFieldBlur::Unread;
        };
        let has_rounding = self.has_rounding_options();
        let keeps_value = !had_manual_input && !has_rounding;
        if keeps_value {
            return NumberFieldBlur::Commit(value);
        }
        if has_rounding {
            let rounded = self.without_float_noise(parsed);
            return NumberFieldBlur::Commit(Some(rounded));
        }
        NumberFieldBlur::Commit(Some(parsed))
    }

    pub fn is_typeable(&self, text: &str) -> bool {
        let allowed = self.allowed_symbols();
        text.chars().all(|character| {
            let is_digit = character.is_ascii_digit();
            let is_minus = MINUS_SIGNS.contains(&character);
            let is_symbol = allowed.contains(&character);
            let is_control = is_format_control(character);
            is_digit || is_minus || is_symbol || is_control
        })
    }

    pub fn key_action(&self, key: &NumberFieldKey<'_>, text: &str) -> NumberFieldKeyAction {
        let allowed = self.allowed_symbols();
        let is_allowed_symbol = self.is_allowed_symbol(key, text, &allowed);
        let is_navigate_key = NAVIGATE_KEYS.contains(&key.key);
        let is_up = key.key == ARROW_UP;
        let is_down = key.key == ARROW_DOWN;
        let is_step_key = is_up || is_down;
        let is_alt_alone = key.alt && !is_step_key;
        let is_shortcut = key.ctrl || key.meta;
        let is_digit = is_digit_key(key.key);
        let passes = [
            key.is_composing,
            is_alt_alone,
            is_shortcut,
            is_allowed_symbol,
            is_digit,
            is_navigate_key,
        ];
        let is_passed = passes.contains(&true);
        if is_passed {
            return NumberFieldKeyAction::Pass;
        }
        let bound = self.bound_of(key.key);
        let length = key.key.encode_utf16().count();
        let is_named_key = length > 1;
        let is_left_to_browser = is_named_key && !is_step_key && bound.is_none();
        if is_left_to_browser {
            return NumberFieldKeyAction::Pass;
        }
        if is_up {
            return NumberFieldKeyAction::Step(1.0);
        }
        if is_down {
            return NumberFieldKeyAction::Step(-1.0);
        }
        let Some(value) = bound else {
            return NumberFieldKeyAction::Refuse;
        };
        NumberFieldKeyAction::Bound(value)
    }

    fn bound_of(&self, key: &str) -> Option<f64> {
        if key == HOME {
            return self.min;
        }
        if key == END {
            return self.max;
        }
        None
    }

    fn is_allowed_symbol(&self, key: &NumberFieldKey<'_>, text: &str, allowed: &[char]) -> bool {
        let typed = single_character_of(key.key);
        let mut is_allowed = typed.is_some_and(|character| allowed.contains(&character));
        let text_length = text.encode_utf16().count();
        let is_all_selected = key.selection == Some((0, text_length));
        let sign_groups: [&[char]; 2] = [&MINUS_SIGNS, &PLUS_SIGNS];
        for signs in sign_groups {
            let is_sign_key = key.key.chars().any(|character| signs.contains(&character));
            let takes_sign = allowed.iter().any(|character| signs.contains(character));
            let is_sign = is_sign_key && takes_sign;
            if !is_sign {
                continue;
            }
            let existing = utf16_index_of_any(text, signs);
            let is_replacing = existing.is_some_and(|index| contains_index(key.selection, index));
            let has_sign = has_any_sign(text);
            is_allowed = !has_sign || is_all_selected || is_replacing;
        }
        let details = self.symbols();
        for symbol in details.into_iter().flatten() {
            let is_symbol_key = key.key == symbol;
            if !is_symbol_key {
                continue;
            }
            let found = utf16_find(text, &symbol);
            let is_highlighted = found.is_some_and(|index| contains_index(key.selection, index));
            let is_absent = found.is_none();
            is_allowed = is_absent || is_all_selected || is_highlighted;
        }
        is_allowed
    }

    fn symbols(&self) -> [Option<String>; 3] {
        let parts = self.sample_parts();
        let decimal = Some(DECIMAL.to_string());
        let currency = last_part_of(&parts, NumberPartKind::Currency);
        let percent = last_part_of(&parts, NumberPartKind::PercentSign);
        [decimal, currency, percent]
    }

    fn allowed_symbols(&self) -> Vec<char> {
        let mut allowed = BASE_NON_NUMERIC_SYMBOLS.to_vec();
        allowed.push(DECIMAL);
        let parts = self.sample_parts();
        for part in &parts {
            let is_digits = is_digit_part(part.kind);
            if is_digits {
                continue;
            }
            allowed.extend(part.value.chars());
            let has_space = part.value.chars().any(is_space_separator);
            if has_space {
                allowed.push(SPACE);
            }
        }
        let is_percent = self.format.style == NumberStyle::Percent;
        let is_unit_percent = self.format.style == NumberStyle::Unit(MeasureUnit::Percent);
        let takes_percent = is_percent || is_unit_percent;
        if takes_percent {
            allowed.extend(PERCENTAGES);
        }
        if is_percent {
            allowed.extend(PERMILLE);
        }
        allowed.extend(PLUS_SIGNS);
        let takes_negatives = self.lowest() < 0.0;
        if takes_negatives {
            allowed.extend(MINUS_SIGNS);
        }
        allowed
    }

    fn sample_parts(&self) -> Vec<NumberPart> {
        let made = NumberFormat::new(self.locale, &self.format);
        let Ok(format) = made else {
            return Vec::new();
        };
        format.format_to_parts(SAMPLE_FORMAT_NUMBER)
    }

    fn has_rounding_options(&self) -> bool {
        let has_minimum = self.format.minimum_fraction_digits.is_some();
        let has_maximum = self.format.maximum_fraction_digits.is_some();
        has_minimum || has_maximum
    }

    fn without_float_noise(&self, value: f64) -> f64 {
        let is_finite = value.is_finite();
        if !is_finite {
            return value;
        }
        let has_rounding = self.has_rounding_options();
        if !has_rounding {
            return without_binary_noise(value);
        }
        let options = NumberFormatOptions {
            sign_display: SignDisplay::Auto,
            currency_sign: CurrencySign::Standard,
            notation: Notation::Standard,
            use_grouping: Grouping::Off,
            ..self.format
        };
        let made = NumberFormat::new(NumberLocale::EnUs, &options);
        let Ok(formatter) = made else {
            return value;
        };
        let rounded_text = formatter.format(value);
        let parsed = parse_number(&rounded_text, NumberLocale::EnUs, &self.format);
        let Some(rounded) = parsed else {
            return value;
        };
        let written_again = formatter.format(rounded);
        let reads_back = written_again == rounded_text;
        if reads_back {
            return rounded;
        }
        value
    }
}

pub fn is_change(
    validated: Option<f64>,
    unvalidated: Option<f64>,
    value: Option<f64>,
    reason: NumberFieldChangeReason,
    allows_sync: bool,
) -> bool {
    let differs = validated != value;
    let is_input = reason.is_input();
    let entered_differs = unvalidated != value;
    let entered_changes = entered_differs || !allows_sync;
    let input_changes = is_input && entered_changes;
    differs || input_changes
}

pub fn attribute_text_of(value: Option<f64>) -> String {
    let Some(number) = value else {
        return String::new();
    };
    js_number(number)
}

pub fn pasted_text_of(text: &str, start: usize, end: usize, pasted: &str) -> (String, usize) {
    let start_byte = byte_index_of(text, start);
    let end_byte = byte_index_of(text, end);
    let before = text.get(..start_byte).unwrap_or_default();
    let after = text.get(end_byte..).unwrap_or_default();
    let joined = format!("{before}{pasted}{after}");
    let pasted_length = pasted.encode_utf16().count();
    let caret = start + pasted_length;
    (joined, caret)
}

fn parse_number(text: &str, locale: NumberLocale, options: &NumberFormatOptions) -> Option<f64> {
    let without_controls: String = text
        .chars()
        .filter(|character| !is_format_control(*character))
        .collect();
    let trimmed = without_controls.trim();
    let signs_unified: String = trimmed.chars().map(ascii_sign_of).collect();
    let (body, is_negative) = unsigned_of(&signs_unified);
    let is_infinity_word = body.eq_ignore_ascii_case(INFINITY_WORD);
    let has_infinity_sign = body.contains(INFINITY_SIGN);
    let is_infinite = is_infinity_word || has_infinity_sign;
    if is_infinite {
        return None;
    }
    let unformatted = unformatted_of(&body, locale, options);
    let with_one_point = with_last_point_only(&unformatted);
    let sign = minus_if(is_negative);
    let target = format!("{sign}{with_one_point}");
    let parsed = parse_float(&target);
    let shifted = shifted_for_percent(parsed, text, options);
    let is_finite = shifted.is_finite();
    if !is_finite {
        return None;
    }
    Some(shifted)
}

fn minus_if(is_negative: bool) -> &'static str {
    if is_negative {
        return "-";
    }
    ""
}

fn unformatted_of(body: &str, locale: NumberLocale, options: &NumberFormatOptions) -> String {
    let parts = parts_of_one(locale, options);
    let currency = last_part_of(&parts, NumberPartKind::Currency);
    let units: Vec<String> = parts
        .iter()
        .filter(|part| part.kind == NumberPartKind::Unit)
        .map(|part| part.value.clone())
        .collect();
    let mut unformatted = body.replace(GROUP, "");
    unformatted = unformatted.replace(OTHER_DECIMALS, ".");
    unformatted = unformatted.replace(OTHER_GROUPS, "");
    if let Some(symbol) = currency {
        unformatted = unformatted.replace(&symbol, "");
    }
    for unit in units {
        unformatted = unformatted.replace(&unit, "");
    }
    unformatted = unformatted.replace(PERCENTAGES, "");
    unformatted.replace(PERMILLE, "")
}

fn parts_of_one(locale: NumberLocale, options: &NumberFormatOptions) -> Vec<NumberPart> {
    let made = NumberFormat::new(locale, options);
    let Ok(format) = made else {
        return Vec::new();
    };
    format.format_to_parts(1.0)
}

fn with_last_point_only(text: &str) -> String {
    let Some(last) = text.rfind(DECIMAL) else {
        return text.to_string();
    };
    let before = text[..last].replace(DECIMAL, "");
    let after = text[last + 1..].replace(DECIMAL, "");
    format!("{before}.{after}")
}

fn shifted_for_percent(number: f64, text: &str, options: &NumberFormatOptions) -> f64 {
    let is_percent_style = options.style == NumberStyle::Percent;
    let is_unit_percent = options.style == NumberStyle::Unit(MeasureUnit::Percent);
    let has_percent_sign = text.contains(PERCENTAGES);
    let has_percent = has_percent_sign || is_percent_style;
    let has_permille = text.contains(PERMILLE);
    if has_permille {
        return shift_decimal(number, PERMILLE_SHIFT);
    }
    let divides = !is_unit_percent && has_percent;
    if divides {
        return shift_decimal(number, PERCENT_SHIFT);
    }
    number
}

fn shift_decimal(number: f64, exponent_delta: i32) -> f64 {
    let written = js_number(number);
    let (coefficient, exponent) = written.split_once('e').unwrap_or((written.as_str(), "0"));
    let exponent = exponent.parse::<i32>().unwrap_or(0);
    let shifted = exponent + exponent_delta;
    let moved = format!("{coefficient}e{shifted}");
    moved.parse::<f64>().unwrap_or(f64::NAN)
}

fn unsigned_of(text: &str) -> (String, bool) {
    let mut is_negative = false;
    let mut body = text.to_string();
    let trailing_end = body.trim_end().len();
    let trailing = body[..trailing_end].chars().next_back();
    if let Some(sign) = trailing.filter(|character| is_ascii_sign(*character)) {
        is_negative = sign == '-';
        let sign_start = trailing_end - sign.len_utf8();
        body.truncate(sign_start);
    }
    let leading_start = body.len() - body.trim_start().len();
    let leading = body[leading_start..].chars().next();
    if let Some(sign) = leading.filter(|character| is_ascii_sign(*character)) {
        let leading_is_minus = sign == '-';
        is_negative = is_negative || leading_is_minus;
        let after = leading_start + sign.len_utf8();
        body = body[after..].to_string();
    }
    (body, is_negative)
}

fn is_ascii_sign(character: char) -> bool {
    character == '-' || character == '+'
}

fn ascii_sign_of(character: char) -> char {
    let is_minus = MINUS_SIGNS.contains(&character);
    if is_minus {
        return '-';
    }
    let is_plus = PLUS_SIGNS.contains(&character);
    if is_plus {
        return '+';
    }
    character
}

fn without_binary_noise(value: f64) -> f64 {
    let written = format!("{value:.precision$e}", precision = CLEANUP_FRACTION_DIGITS);
    let rounded = written.parse::<f64>().unwrap_or(value);
    let cleanup_delta = (rounded - value).abs();
    let magnitude = value.abs().max(1.0);
    let relative = f64::EPSILON * magnitude;
    let tolerance = relative.min(MAX_FLOATING_POINT_CLEANUP_DELTA);
    let is_noise = cleanup_delta <= tolerance;
    if is_noise {
        return rounded;
    }
    value
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let below_max = value.min(max);
    below_max.max(min)
}

fn is_digit_part(kind: NumberPartKind) -> bool {
    matches!(
        kind,
        NumberPartKind::Integer | NumberPartKind::Fraction | NumberPartKind::Compact
    )
}

fn is_digit_key(key: &str) -> bool {
    let typed = single_character_of(key);
    typed.is_some_and(|character| character.is_ascii_digit())
}

fn last_part_of(parts: &[NumberPart], kind: NumberPartKind) -> Option<String> {
    let found = parts.iter().rev().find(|part| part.kind == kind);
    found.map(|part| part.value.clone())
}

fn single_character_of(key: &str) -> Option<char> {
    let mut characters = key.chars();
    let first = characters.next()?;
    let has_more = characters.next().is_some();
    if has_more {
        return None;
    }
    Some(first)
}

fn has_any_sign(text: &str) -> bool {
    text.chars().any(|character| {
        let is_minus = MINUS_SIGNS.contains(&character);
        let is_plus = PLUS_SIGNS.contains(&character);
        is_minus || is_plus
    })
}

fn contains_index(selection: Option<(usize, usize)>, index: usize) -> bool {
    let Some((start, end)) = selection else {
        return false;
    };
    let is_after_start = index >= start;
    let is_before_end = index < end;
    is_after_start && is_before_end
}

fn utf16_index_of_any(text: &str, characters: &[char]) -> Option<usize> {
    let mut index = 0;
    for character in text.chars() {
        let matches = characters.contains(&character);
        if matches {
            return Some(index);
        }
        index += character.len_utf16();
    }
    None
}

fn utf16_find(text: &str, needle: &str) -> Option<usize> {
    let byte_index = text.find(needle)?;
    let before = &text[..byte_index];
    let index = before.encode_utf16().count();
    Some(index)
}

fn byte_index_of(text: &str, index: usize) -> usize {
    let mut units = 0;
    for (byte, character) in text.char_indices() {
        let is_reached = units >= index;
        if is_reached {
            return byte;
        }
        units += character.len_utf16();
    }
    text.len()
}

fn is_space_separator(character: char) -> bool {
    matches!(
        character,
        ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

fn is_format_control(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
    )
}
