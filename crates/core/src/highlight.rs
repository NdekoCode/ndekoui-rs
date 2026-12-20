//! Code highlighting as ndekoui's chat-code-block draws it with Shiki and
//! the GitHub light and dark themes: the same tokens, colours and markup,
//! with both themes written as CSS variables on every token. It reads
//! TypeScript, JavaScript and their JSX forms, Rust, JSON and shell scripts;
//! any other language shows as plain text, as Shiki shows `text`.

use std::fmt::Write as _;

/// The opening of the highlighted block, with both themes' page colours.
const PRE_OPEN: &str = "<pre class=\"shiki shiki-themes github-light github-dark\" style=\"--shiki-light:#24292e;--shiki-dark:#e1e4e8;--shiki-light-bg:#fff;--shiki-dark-bg:#24292e\" tabindex=\"0\"><code>";

const PRE_CLOSE: &str = "</code></pre>";

/// A colour of the GitHub themes, light and dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Text with no scope of its own.
    Plain,
    /// Keywords, storage and operators.
    Keyword,
    /// Strings and their quotes.
    String,
    /// Constants, numbers and properties of the language.
    Constant,
    /// Functions, types and classes.
    Entity,
    /// Comments.
    Comment,
    /// Parameters and the members of a type.
    Parameter,
    /// The body of a regular expression.
    Regexp,
    /// JSX tags written in lower case.
    Tag,
}

impl Tone {
    /// The colour in the light theme.
    pub fn light(self) -> &'static str {
        match self {
            Self::Plain => "#24292E",
            Self::Keyword => "#D73A49",
            Self::String => "#032F62",
            Self::Constant => "#005CC5",
            Self::Entity => "#6F42C1",
            Self::Comment => "#6A737D",
            Self::Parameter => "#E36209",
            Self::Regexp => "#032F62",
            Self::Tag => "#22863A",
        }
    }

    /// The colour in the dark theme.
    pub fn dark(self) -> &'static str {
        match self {
            Self::Plain => "#E1E4E8",
            Self::Keyword => "#F97583",
            Self::String => "#9ECBFF",
            Self::Constant => "#79B8FF",
            Self::Entity => "#B392F0",
            Self::Comment => "#6A737D",
            Self::Parameter => "#FFAB70",
            Self::Regexp => "#DBEDFF",
            Self::Tag => "#85E89D",
        }
    }
}

/// One coloured run of a line. Plain text has no tone and no style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemedToken {
    /// The text of the run.
    pub text: String,
    /// Its colour, none for a language read as plain text.
    pub tone: Option<Tone>,
}

/// The grammars this module reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grammar {
    Script { allows_jsx: bool },
    Rust,
    Json,
    Shell,
    Text,
}

fn grammar_of(language: &str) -> Grammar {
    let language = language.to_ascii_lowercase();
    match language.as_str() {
        "ts" | "typescript" | "mts" | "cts" | "js" | "javascript" | "mjs" | "cjs" => {
            Grammar::Script { allows_jsx: false }
        }
        "tsx" | "jsx" => Grammar::Script { allows_jsx: true },
        "rust" | "rs" => Grammar::Rust,
        "json" | "jsonc" | "json5" => Grammar::Json,
        "bash" | "sh" | "shell" | "shellscript" | "zsh" => Grammar::Shell,
        _ => Grammar::Text,
    }
}

/// A piece of the code with its colour, before the pieces are cut into
/// lines and merged.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Piece {
    text: String,
    tone: Tone,
}

/// The highlighted lines of `code` in `language`, each a list of runs,
/// merged as Shiki merges them: neighbours of one colour join, and a run of
/// spaces joins the run after it.
pub fn tokens_of(code: &str, language: &str) -> Vec<Vec<ThemedToken>> {
    let grammar = grammar_of(language);
    if grammar == Grammar::Text {
        return plain_lines_of(code);
    }
    let pieces = match grammar {
        Grammar::Script { allows_jsx } => script::pieces_of(code, allows_jsx),
        Grammar::Rust => rust::pieces_of(code),
        Grammar::Json => json_pieces_of(code),
        Grammar::Shell => shell::pieces_of(code),
        Grammar::Text => Vec::new(),
    };
    let lines = lines_of(pieces);
    lines.into_iter().map(merged_line_of).collect()
}

fn plain_lines_of(code: &str) -> Vec<Vec<ThemedToken>> {
    let lines = code.split('\n');
    let tokens = lines.map(|line| {
        vec![ThemedToken {
            text: line.to_string(),
            tone: None,
        }]
    });
    tokens.collect()
}

/// The pieces cut at each line break, the breaks dropped.
fn lines_of(pieces: Vec<Piece>) -> Vec<Vec<Piece>> {
    let mut lines = vec![Vec::new()];
    for piece in pieces {
        let mut parts = piece.text.split('\n');
        let first = parts.next().unwrap_or_default();
        push_piece(&mut lines, first, piece.tone);
        for part in parts {
            lines.push(Vec::new());
            push_piece(&mut lines, part, piece.tone);
        }
    }
    lines
}

fn push_piece(lines: &mut [Vec<Piece>], text: &str, tone: Tone) {
    if text.is_empty() {
        return;
    }
    let Some(line) = lines.last_mut() else {
        return;
    };
    line.push(Piece {
        text: text.to_string(),
        tone,
    });
}

fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

/// Joins neighbours of one colour, then gives each run of spaces to the run
/// after it, as Shiki does.
fn merged_line_of(line: Vec<Piece>) -> Vec<ThemedToken> {
    let mut joined: Vec<Piece> = Vec::new();
    for piece in line {
        let previous = joined.last_mut();
        let Some(previous) = previous else {
            joined.push(piece);
            continue;
        };
        let has_same_tone = previous.tone == piece.tone;
        if has_same_tone {
            previous.text.push_str(&piece.text);
            continue;
        }
        joined.push(piece);
    }
    let mut merged = Vec::new();
    let mut carried = String::new();
    let count = joined.len();
    for (index, piece) in joined.into_iter().enumerate() {
        let is_last = index + 1 == count;
        let is_carried = is_blank(&piece.text) && !is_last;
        if is_carried {
            carried.push_str(&piece.text);
            continue;
        }
        let mut text = std::mem::take(&mut carried);
        text.push_str(&piece.text);
        merged.push(ThemedToken {
            text,
            tone: Some(piece.tone),
        });
    }
    merged
}

/// Escapes text as Shiki's HTML writer does: `&` and `<` only.
fn escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&#x26;"),
            '<' => escaped.push_str("&#x3C;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn write_token(html: &mut String, token: &ThemedToken) {
    let text = escaped(&token.text);
    let Some(tone) = token.tone else {
        let _ = write!(html, "<span>{text}</span>");
        return;
    };
    let light = tone.light();
    let dark = tone.dark();
    let _ = write!(
        html,
        "<span style=\"--shiki-light:{light};--shiki-dark:{dark}\">{text}</span>"
    );
}

/// `code` in `language` as Shiki's `codeToHtml` writes it with the GitHub
/// light and dark themes and no default colour.
pub fn highlighted_html(code: &str, language: &str) -> String {
    let lines = tokens_of(code, language);
    let mut html = String::from(PRE_OPEN);
    for (index, line) in lines.iter().enumerate() {
        let is_first = index == 0;
        if !is_first {
            html.push('\n');
        }
        html.push_str("<span class=\"line\">");
        for token in line {
            write_token(&mut html, token);
        }
        html.push_str("</span>");
    }
    html.push_str(PRE_CLOSE);
    html
}

/// A JSON text: keys as constants, strings, numbers and literals.
fn json_pieces_of(code: &str) -> Vec<Piece> {
    let characters: Vec<char> = code.chars().collect();
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        if character == '"' {
            let end = quoted_end(&characters, at);
            let text: String = characters[at..end].iter().collect();
            let next = next_visible(&characters, end);
            let is_key = next == Some(':');
            let mut tone = Tone::String;
            if is_key {
                tone = Tone::Constant;
            }
            pieces.push(Piece { text, tone });
            at = end;
            continue;
        }
        let is_word_start = is_json_word_start(character);
        if is_word_start {
            let end = run_end(&characters, at, is_json_word_part);
            let text: String = characters[at..end].iter().collect();
            pieces.push(Piece {
                text,
                tone: Tone::Constant,
            });
            at = end;
            continue;
        }
        pieces.push(Piece {
            text: character.to_string(),
            tone: Tone::Plain,
        });
        at += 1;
    }
    pieces
}

/// The index after a quoted string that starts at `start`, or the end of
/// its line when it never closes.
fn quoted_end(characters: &[char], start: usize) -> usize {
    let quote = characters[start];
    let mut at = start + 1;
    while at < characters.len() {
        let character = characters[at];
        if character == '\\' {
            at += 2;
            continue;
        }
        if character == '\n' {
            return at;
        }
        at += 1;
        if character == quote {
            return at;
        }
    }
    characters.len()
}

fn is_json_word_start(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_minus = character == '-';
    is_alphanumeric || is_minus
}

fn is_json_word_part(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_number_sign = ".+-".contains(character);
    is_alphanumeric || is_number_sign
}

/// A space or a tab, but not a line break.
fn is_inline_space(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_break = character == '\n';
    is_space && !is_break
}

fn next_visible(characters: &[char], start: usize) -> Option<char> {
    let rest = characters.get(start..)?;
    rest.iter().copied().find(|c| !c.is_whitespace())
}

fn run_end(characters: &[char], start: usize, belongs: impl Fn(char) -> bool) -> usize {
    let mut at = start;
    while at < characters.len() && belongs(characters[at]) {
        at += 1;
    }
    at
}

mod shell {
    //! Shell scripts: the command of each line, its options and arguments.

    use super::{Piece, Tone, is_inline_space, quoted_end, run_end};

    const KEYWORDS: [&str; 16] = [
        "export", "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "case",
        "esac", "function", "return", "local",
    ];

    const OPERATORS: &str = "|&;=<>";

    /// A character of a word: neither a space, an operator nor a quote.
    fn is_word_part(character: char) -> bool {
        let is_space = character.is_whitespace();
        let is_operator = OPERATORS.contains(character);
        let is_quote = character == '"' || character == '\'';
        let is_boundary = is_space || is_operator || is_quote;
        !is_boundary
    }

    fn tone_of_word(word: &str, is_command: bool) -> Tone {
        let is_keyword = KEYWORDS.contains(&word);
        if is_keyword {
            return Tone::Keyword;
        }
        if is_command {
            return Tone::Entity;
        }
        let is_option = word.starts_with('-');
        if is_option {
            return Tone::Constant;
        }
        Tone::String
    }

    /// The pieces of a shell script.
    pub(super) fn pieces_of(code: &str) -> Vec<Piece> {
        let characters: Vec<char> = code.chars().collect();
        let mut pieces = Vec::new();
        let mut at = 0;
        let mut expects_command = true;
        while at < characters.len() {
            let character = characters[at];
            if character == '\n' {
                pieces.push(Piece {
                    text: "\n".to_string(),
                    tone: Tone::Plain,
                });
                expects_command = true;
                at += 1;
                continue;
            }
            if character.is_whitespace() {
                let end = run_end(&characters, at, is_inline_space);
                let text: String = characters[at..end].iter().collect();
                pieces.push(Piece {
                    text,
                    tone: Tone::Plain,
                });
                at = end;
                continue;
            }
            if character == '#' {
                let end = run_end(&characters, at, |c| c != '\n');
                let text: String = characters[at..end].iter().collect();
                pieces.push(Piece {
                    text,
                    tone: Tone::Comment,
                });
                at = end;
                continue;
            }
            let is_quote = character == '"' || character == '\'';
            if is_quote {
                let end = quoted_end(&characters, at);
                let text: String = characters[at..end].iter().collect();
                pieces.push(Piece {
                    text,
                    tone: Tone::String,
                });
                expects_command = false;
                at = end;
                continue;
            }
            if OPERATORS.contains(character) {
                pieces.push(Piece {
                    text: character.to_string(),
                    tone: Tone::Keyword,
                });
                let is_separator = character != '=';
                expects_command = is_separator;
                at += 1;
                continue;
            }
            let end = run_end(&characters, at, is_word_part);
            let text: String = characters[at..end].iter().collect();
            let is_assignment = characters.get(end) == Some(&'=');
            let mut tone = tone_of_word(&text, expects_command);
            if is_assignment {
                tone = Tone::Plain;
            }
            let is_keyword = tone == Tone::Keyword;
            expects_command = is_keyword;
            pieces.push(Piece { text, tone });
            at = end;
        }
        pieces
    }
}

mod rust;
mod script;
