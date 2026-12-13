/// What a piece of a SQL line is, for its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqlTokenKind {
    Keyword,
    Function,
    String,
    Number,
    Comment,
    Plain,
}

/// A piece of a SQL line and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SqlToken {
    pub text: String,
    pub kind: SqlTokenKind,
}

const KEYWORDS: [&str; 25] = [
    "SELECT", "FROM", "WHERE", "GROUP", "BY", "ORDER", "HAVING", "LIMIT", "AS", "AND", "OR", "NOT",
    "IN", "IS", "NULL", "JOIN", "LEFT", "INNER", "ON", "DISTINCT", "DESC", "ASC", "BETWEEN",
    "LIKE", "WITH",
];

const QUOTE: char = '\'';

const COMMENT_OPENING: [char; 2] = ['-', '-'];

fn is_word_char(character: &char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    is_alphanumeric || *character == '_'
}

fn is_word_start(character: &char) -> bool {
    let is_letter = character.is_ascii_alphabetic();
    is_letter || *character == '_'
}

fn is_word_at(chars: &[char], index: usize) -> bool {
    chars.get(index).is_some_and(is_word_char)
}

/// Where a run of characters that pass `test` ends, from `start`.
fn run_end(chars: &[char], start: usize, test: fn(&char) -> bool) -> usize {
    let mut index = start;
    while chars.get(index).is_some_and(test) {
        index += 1;
    }
    index
}

/// A comment runs to the end of the line.
fn comment_end(chars: &[char], start: usize) -> Option<usize> {
    let opening = chars.get(start..start + 2);
    let opens = opening == Some(&COMMENT_OPENING[..]);
    if !opens {
        return None;
    }
    Some(chars.len())
}

/// A quoted string, where two quotes stand for one; the longest one that
/// closes, as the pattern's backtracking finds it.
fn string_end(chars: &[char], start: usize) -> Option<usize> {
    let opens = chars.get(start) == Some(&QUOTE);
    if !opens {
        return None;
    }
    let mut closing = None;
    let mut index = start + 1;
    while index < chars.len() {
        let is_quote = chars[index] == QUOTE;
        if !is_quote {
            index += 1;
            continue;
        }
        closing = Some(index + 1);
        let is_doubled = chars.get(index + 1) == Some(&QUOTE);
        if !is_doubled {
            return closing;
        }
        index += 2;
    }
    closing
}

/// The end of `.` and its digits after a whole number, if there are any.
fn fraction_end(chars: &[char], dot: usize) -> Option<usize> {
    let is_dot = chars.get(dot) == Some(&'.');
    if !is_dot {
        return None;
    }
    let first_digit = dot + 1;
    let end = run_end(chars, first_digit, char::is_ascii_digit);
    if end == first_digit {
        return None;
    }
    Some(end)
}

/// A number standing alone as a word, with or without a fraction.
fn number_end(chars: &[char], start: usize) -> Option<usize> {
    let starts_with_digit = chars.get(start).is_some_and(char::is_ascii_digit);
    if !starts_with_digit {
        return None;
    }
    let previous = start.checked_sub(1);
    let follows_word = previous.is_some_and(|index| is_word_at(chars, index));
    if follows_word {
        return None;
    }
    let whole_end = run_end(chars, start, char::is_ascii_digit);
    let with_fraction = fraction_end(chars, whole_end);
    if let Some(end) = with_fraction {
        let runs_on = is_word_at(chars, end);
        if !runs_on {
            return Some(end);
        }
    }
    let runs_on = is_word_at(chars, whole_end);
    if runs_on {
        return None;
    }
    Some(whole_end)
}

fn word_end(chars: &[char], start: usize) -> Option<usize> {
    let starts_word = chars.get(start).is_some_and(is_word_start);
    if !starts_word {
        return None;
    }
    let end = run_end(chars, start + 1, is_word_char);
    Some(end)
}

fn space_end(chars: &[char], start: usize) -> Option<usize> {
    let end = run_end(chars, start, |character| character.is_whitespace());
    if end == start {
        return None;
    }
    Some(end)
}

fn word_kind_of(word: &str, next_character: Option<&char>) -> SqlTokenKind {
    let upper = word.to_uppercase();
    let is_keyword = KEYWORDS.contains(&upper.as_str());
    if is_keyword {
        return SqlTokenKind::Keyword;
    }
    if next_character == Some(&'(') {
        return SqlTokenKind::Function;
    }
    SqlTokenKind::Plain
}

/// Where the token at `start` ends, and what it is: a comment, a string, a
/// number, a word, a run of spaces, or any other character.
fn token_at(chars: &[char], start: usize) -> (usize, SqlTokenKind) {
    if let Some(end) = comment_end(chars, start) {
        return (end, SqlTokenKind::Comment);
    }
    if let Some(end) = string_end(chars, start) {
        return (end, SqlTokenKind::String);
    }
    if let Some(end) = number_end(chars, start) {
        return (end, SqlTokenKind::Number);
    }
    if let Some(end) = word_end(chars, start) {
        let word: String = chars[start..end].iter().collect();
        let kind = word_kind_of(&word, chars.get(end));
        return (end, kind);
    }
    if let Some(end) = space_end(chars, start) {
        return (end, SqlTokenKind::Plain);
    }
    (start + 1, SqlTokenKind::Plain)
}

/// One line of SQL cut into pieces to colour. Joining their text gives the
/// line back.
pub fn sql_tokens_of(line: &str) -> Vec<SqlToken> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let (end, kind) = token_at(&chars, start);
        let text: String = chars[start..end].iter().collect();
        tokens.push(SqlToken { text, kind });
        start = end;
    }
    tokens
}
