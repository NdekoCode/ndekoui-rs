//! JSON values as ndekoui's parts print them: the text
//! `JSON.stringify(value, null, 2)` writes, a value as chat-tool shows it,
//! and the tokens `JsonView` colours, as `registry/ndeko/ui/json-view.tsx`
//! reads them.

use crate::js::js_number;

/// The members of a JSON object, in the order they were set.
pub type JsonObject = Vec<(String, JsonValue)>;

/// A value `JSON.stringify` prints: what a tool call takes and returns.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    /// A number; one that is not finite prints as `null`.
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(JsonObject),
}

impl JsonValue {
    /// An object with `members`, in their order:
    /// `JsonValue::object([("lines", 1284.into()), ("sent", true.into())])`.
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

/// How far each level of `JSON.stringify(value, null, 2)` steps in.
const INDENT: usize = 2;

/// The text `JSON.stringify(value, null, 2)` writes for `value`.
pub fn json_text(value: &JsonValue) -> String {
    let mut text = String::new();
    write_value(&mut text, value, 0);
    text
}

/// `jsonTextOf`: the text of `value`, and nothing for no value, as
/// `JSON.stringify` gives nothing for `undefined`.
pub fn json_text_of(value: Option<&JsonValue>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    json_text(value)
}

/// chat-tool's `formatValue`: `undefined` for no value, `null`, a string as
/// it is, an array or an object as `JSON.stringify(value, null, 2)` writes
/// it, and a number or a boolean as `String(value)` writes it.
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

/// A number as JSON writes it: as JavaScript prints it, and `null` when it
/// is not finite.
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

/// The line break before the first member, and the comma and line break
/// before each next one.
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

/// `Object.entries`: the members of an object in the order JavaScript keeps
/// them, which `JSON.stringify` follows too. Keys that are array indexes
/// come first, from the smallest, then the others in the order they were
/// set. A key set twice keeps its first place and its last value.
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

/// The largest array index JavaScript knows: 2³² − 2.
const LARGEST_ARRAY_INDEX: u64 = 4_294_967_294;

/// The array index a key spells, when it spells one the way JavaScript
/// writes it: digits only, without a leading zero, up to 2³² − 2.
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

/// A string in quotes, escaped as `JSON.stringify` escapes it.
fn write_quoted(text: &mut String, string: &str) {
    text.push('"');
    for character in string.chars() {
        write_escaped(text, character);
    }
    text.push('"');
}

/// The first character JSON leaves unescaped: below it, a control character.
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

/// What a piece of JSON text is, for its colour in `JsonView`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JsonTokenKind {
    /// A string before a colon: an object's key.
    Key,
    String,
    Number,
    /// `true`, `false` or `null`.
    Literal,
    /// A bracket, a brace, a comma or a colon.
    Mark,
    /// The spaces and line breaks between the others.
    Space,
}

/// A piece of JSON text and what it is.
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

/// `jsonTokensOf`: the pieces of `source`, as json-view's pattern finds
/// them. A character the pattern does not take is left out, as `matchAll`
/// skips it.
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

/// The tokens the pattern matches at `start`, and where the match ends, in
/// the pattern's order: a quoted string and its colon, a number, a literal,
/// a mark, then spaces.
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

/// `("(?:\\.|[^"\\])*")(\s*:)?`: a quoted string, as a key with its colon
/// when one follows, else as a string.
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

/// Where the quoted string that opens at `start` ends, past its closing
/// quote. A backslash takes the next character with it, unless that one
/// ends a line.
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

/// `\s*:` from `start`: where the colon ends, when spaces and a colon come.
fn colon_end_at(characters: &[char], start: usize) -> Option<usize> {
    let spaces_end = spaces_end_at(characters, start);
    let next = characters.get(spaces_end)?;
    let is_colon = *next == ':';
    if !is_colon {
        return None;
    }
    Some(spaces_end + 1)
}

/// `-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?`: where the number at `start` ends.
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

/// Past `.` and its digits, when both come; else `start`.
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

/// Past `e`, its sign and its digits, when they come; else `start`.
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

/// `true|false|null`: where the literal at `start` ends.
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

/// `[{}[\],:]`.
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

/// JavaScript's `\s`: the white space and line terminators of ECMAScript.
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

/// The characters JavaScript's `.` does not take.
fn is_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}
