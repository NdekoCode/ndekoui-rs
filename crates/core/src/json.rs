use crate::js::js_number;

pub type JsonObject = Vec<(String, JsonValue)>;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(JsonObject),
}

impl JsonValue {
    pub fn object<K: Into<String>>(members: impl IntoIterator<Item = (K, JsonValue)>) -> Self {
        let mut object = JsonObject::new();
        for (key, value) in members {
            object.push((key.into(), value));
        }
        Self::Object(object)
    }
}

impl From<bool> for JsonValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for JsonValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for JsonValue {
    fn from(value: i32) -> Self {
        Self::Number(f64::from(value))
    }
}

impl From<&str> for JsonValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<String> for JsonValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<Vec<JsonValue>> for JsonValue {
    fn from(items: Vec<JsonValue>) -> Self {
        Self::Array(items)
    }
}

const INDENT: usize = 2;

pub fn json_text(value: &JsonValue) -> String {
    let mut text = String::new();
    write_value(&mut text, value, 0);
    text
}

pub fn json_text_of(value: Option<&JsonValue>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    json_text(value)
}

pub fn format_value(value: Option<&JsonValue>) -> String {
    let Some(value) = value else {
        return "undefined".to_string();
    };
    match value {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(value) => bool_text_of(*value).to_string(),
        JsonValue::Number(number) => js_number(*number),
        JsonValue::String(string) => string.clone(),
        JsonValue::Array(_) => json_text(value),
        JsonValue::Object(_) => json_text(value),
    }
}

fn write_value(text: &mut String, value: &JsonValue, depth: usize) {
    match value {
        JsonValue::Null => text.push_str("null"),
        JsonValue::Bool(value) => text.push_str(bool_text_of(*value)),
        JsonValue::Number(number) => text.push_str(&number_text_of(*number)),
        JsonValue::String(string) => write_quoted(text, string),
        JsonValue::Array(items) => write_array(text, items, depth),
        JsonValue::Object(members) => write_object(text, members, depth),
    }
}

fn bool_text_of(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

fn number_text_of(number: f64) -> String {
    let is_finite = number.is_finite();
    if !is_finite {
        return "null".to_string();
    }
    js_number(number)
}

fn write_array(text: &mut String, items: &[JsonValue], depth: usize) {
    let is_empty = items.is_empty();
    if is_empty {
        text.push_str("[]");
        return;
    }
    let inner = depth + INDENT;
    text.push('[');
    for (index, item) in items.iter().enumerate() {
        write_separator(text, index);
        push_indent(text, inner);
        write_value(text, item, inner);
    }
    text.push('\n');
    push_indent(text, depth);
    text.push(']');
}

fn write_object(text: &mut String, members: &[(String, JsonValue)], depth: usize) {
    let entries = entries_of(members);
    let is_empty = entries.is_empty();
    if is_empty {
        text.push_str("{}");
        return;
    }
    let inner = depth + INDENT;
    text.push('{');
    for (index, (key, value)) in entries.iter().enumerate() {
        write_separator(text, index);
        push_indent(text, inner);
        write_quoted(text, key);
        text.push_str(": ");
        write_value(text, value, inner);
    }
    text.push('\n');
    push_indent(text, depth);
    text.push('}');
}

fn write_separator(text: &mut String, index: usize) {
    let is_first = index == 0;
    if !is_first {
        text.push(',');
    }
    text.push('\n');
}

fn push_indent(text: &mut String, width: usize) {
    for _ in 0..width {
        text.push(' ');
    }
}

pub fn entries_of(members: &[(String, JsonValue)]) -> Vec<(&str, &JsonValue)> {
    let mut indexed: Vec<(u32, &str, &JsonValue)> = Vec::new();
    let mut named: Vec<(&str, &JsonValue)> = Vec::new();
    for (key, value) in members {
        let key = key.as_str();
        let index = array_index_of(key);
        match index {
            Some(index) => set_indexed(&mut indexed, index, key, value),
            None => set_named(&mut named, key, value),
        }
    }
    indexed.sort_by_key(|(index, _, _)| *index);
    let mut entries = Vec::new();
    for (_, key, value) in indexed {
        entries.push((key, value));
    }
    entries.extend(named);
    entries
}

fn set_indexed<'a>(
    indexed: &mut Vec<(u32, &'a str, &'a JsonValue)>,
    index: u32,
    key: &'a str,
    value: &'a JsonValue,
) {
    let found = indexed.iter_mut().find(|(other, _, _)| *other == index);
    let Some(member) = found else {
        indexed.push((index, key, value));
        return;
    };
    member.2 = value;
}

fn set_named<'a>(named: &mut Vec<(&'a str, &'a JsonValue)>, key: &'a str, value: &'a JsonValue) {
    let found = named.iter_mut().find(|(other, _)| *other == key);
    let Some(member) = found else {
        named.push((key, value));
        return;
    };
    member.1 = value;
}

const LARGEST_ARRAY_INDEX: u64 = 4_294_967_294;

fn array_index_of(key: &str) -> Option<u32> {
    let has_digits = !key.is_empty();
    let is_all_digits = key.bytes().all(|byte| byte.is_ascii_digit());
    let is_long = key.len() > 1;
    let starts_with_zero = key.starts_with('0');
    let has_leading_zero = is_long && starts_with_zero;
    let is_canonical = has_digits && is_all_digits && !has_leading_zero;
    if !is_canonical {
        return None;
    }
    let number: u64 = key.parse().ok()?;
    let is_in_range = number <= LARGEST_ARRAY_INDEX;
    if !is_in_range {
        return None;
    }
    u32::try_from(number).ok()
}

fn write_quoted(text: &mut String, string: &str) {
    text.push('"');
    for character in string.chars() {
        write_escaped(text, character);
    }
    text.push('"');
}

const FIRST_PLAIN_CHARACTER: char = ' ';

fn write_escaped(text: &mut String, character: char) {
    match character {
        '"' => text.push_str("\\\""),
        '\\' => text.push_str("\\\\"),
        '\u{8}' => text.push_str("\\b"),
        '\u{c}' => text.push_str("\\f"),
        '\n' => text.push_str("\\n"),
        '\r' => text.push_str("\\r"),
        '\t' => text.push_str("\\t"),
        _ => write_plain_or_coded(text, character),
    }
}

fn write_plain_or_coded(text: &mut String, character: char) {
    let is_control = character < FIRST_PLAIN_CHARACTER;
    if !is_control {
        text.push(character);
        return;
    }
    let code = u32::from(character);
    let coded = format!("\\u{code:04x}");
    text.push_str(&coded);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JsonTokenKind {
    Key,
    String,
    Number,
    Literal,
    Mark,
    Space,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonToken {
    pub kind: JsonTokenKind,
    pub text: String,
}

impl JsonToken {
    fn new(kind: JsonTokenKind, characters: &[char]) -> Self {
        let text = characters.iter().collect();
        Self { kind, text }
    }
}

pub fn json_tokens_of(source: &str) -> Vec<JsonToken> {
    let characters: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < characters.len() {
        let found = tokens_at(&characters, index);
        let Some((found_tokens, next)) = found else {
            index += 1;
            continue;
        };
        tokens.extend(found_tokens);
        index = next;
    }
    tokens
}

fn tokens_at(characters: &[char], start: usize) -> Option<(Vec<JsonToken>, usize)> {
    let quoted = quoted_tokens_at(characters, start);
    if quoted.is_some() {
        return quoted;
    }
    let number_end = number_end_at(characters, start);
    if let Some(end) = number_end {
        return single_token(characters, JsonTokenKind::Number, start, end);
    }
    let literal_end = literal_end_at(characters, start);
    if let Some(end) = literal_end {
        return single_token(characters, JsonTokenKind::Literal, start, end);
    }
    let is_mark = is_mark(characters[start]);
    if is_mark {
        let end = start + 1;
        return single_token(characters, JsonTokenKind::Mark, start, end);
    }
    let space_end = spaces_end_at(characters, start);
    let has_spaces = space_end > start;
    if has_spaces {
        return single_token(characters, JsonTokenKind::Space, start, space_end);
    }
    None
}

fn single_token(
    characters: &[char],
    kind: JsonTokenKind,
    start: usize,
    end: usize,
) -> Option<(Vec<JsonToken>, usize)> {
    let token = JsonToken::new(kind, &characters[start..end]);
    Some((vec![token], end))
}

fn quoted_tokens_at(characters: &[char], start: usize) -> Option<(Vec<JsonToken>, usize)> {
    let quote_end = quoted_end_at(characters, start)?;
    let quoted = &characters[start..quote_end];
    let colon_end = colon_end_at(characters, quote_end);
    let Some(colon_end) = colon_end else {
        let token = JsonToken::new(JsonTokenKind::String, quoted);
        return Some((vec![token], quote_end));
    };
    let key = JsonToken::new(JsonTokenKind::Key, quoted);
    let colon = JsonToken::new(JsonTokenKind::Mark, &characters[quote_end..colon_end]);
    Some((vec![key, colon], colon_end))
}

fn quoted_end_at(characters: &[char], start: usize) -> Option<usize> {
    let opens = characters[start] == '"';
    if !opens {
        return None;
    }
    let mut index = start + 1;
    while index < characters.len() {
        let character = characters[index];
        let closes = character == '"';
        if closes {
            return Some(index + 1);
        }
        let is_escape = character == '\\';
        if !is_escape {
            index += 1;
            continue;
        }
        let escaped = characters.get(index + 1)?;
        let ends_line = is_line_terminator(*escaped);
        if ends_line {
            return None;
        }
        index += 2;
    }
    None
}

fn colon_end_at(characters: &[char], start: usize) -> Option<usize> {
    let spaces_end = spaces_end_at(characters, start);
    let next = characters.get(spaces_end)?;
    let is_colon = *next == ':';
    if !is_colon {
        return None;
    }
    Some(spaces_end + 1)
}

fn number_end_at(characters: &[char], start: usize) -> Option<usize> {
    let mut index = start;
    let has_minus = characters[index] == '-';
    if has_minus {
        index += 1;
    }
    let integer_end = digits_end_at(characters, index);
    let has_integer = integer_end > index;
    if !has_integer {
        return None;
    }
    index = integer_end;
    index = fraction_end_at(characters, index);
    index = exponent_end_at(characters, index);
    Some(index)
}

fn fraction_end_at(characters: &[char], start: usize) -> usize {
    let has_point = characters.get(start) == Some(&'.');
    if !has_point {
        return start;
    }
    let digits_start = start + 1;
    let digits_end = digits_end_at(characters, digits_start);
    let has_digits = digits_end > digits_start;
    if !has_digits {
        return start;
    }
    digits_end
}

fn exponent_end_at(characters: &[char], start: usize) -> usize {
    let marker = characters.get(start);
    let has_marker = matches!(marker, Some('e') | Some('E'));
    if !has_marker {
        return start;
    }
    let mut digits_start = start + 1;
    let sign = characters.get(digits_start);
    let has_sign = matches!(sign, Some('+') | Some('-'));
    if has_sign {
        digits_start += 1;
    }
    let digits_end = digits_end_at(characters, digits_start);
    let has_digits = digits_end > digits_start;
    if !has_digits {
        return start;
    }
    digits_end
}

fn digits_end_at(characters: &[char], start: usize) -> usize {
    let mut index = start;
    while index < characters.len() {
        let is_digit = characters[index].is_ascii_digit();
        if !is_digit {
            break;
        }
        index += 1;
    }
    index
}

const LITERALS: [&str; 3] = ["true", "false", "null"];

fn literal_end_at(characters: &[char], start: usize) -> Option<usize> {
    for literal in LITERALS {
        let is_here = spells_at(characters, start, literal);
        if is_here {
            let length = literal.chars().count();
            return Some(start + length);
        }
    }
    None
}

fn spells_at(characters: &[char], start: usize, word: &str) -> bool {
    let positions = start..;
    for (index, expected) in positions.zip(word.chars()) {
        let found = characters.get(index);
        let is_same = found == Some(&expected);
        if !is_same {
            return false;
        }
    }
    true
}

fn is_mark(character: char) -> bool {
    matches!(character, '{' | '}' | '[' | ']' | ',' | ':')
}

fn spaces_end_at(characters: &[char], start: usize) -> usize {
    let mut index = start;
    while index < characters.len() {
        let is_space = is_js_space(characters[index]);
        if !is_space {
            break;
        }
        index += 1;
    }
    index
}

fn is_js_space(character: char) -> bool {
    let is_ascii_space = matches!(character, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ');
    let is_wide_space = matches!(
        character,
        '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    );
    let ends_line = is_line_terminator(character);
    is_ascii_space || is_wide_space || ends_line
}

fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}
