#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Name,
    Quiet,
    Comment,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Run<'a> {
    pub text: &'a str,
    pub tone: Tone,
}

const KEYWORDS: [&str; 38] = [
    "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

fn is_word_part(character: char) -> bool {
    let is_alphanumeric = character.is_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

fn word_length_of(text: &str) -> usize {
    let end = text.find(|character| !is_word_part(character));
    end.unwrap_or(text.len())
}

fn end_after(text: &str, mark: &str) -> usize {
    let Some(start) = text.find(mark) else {
        return text.len();
    };
    start + mark.len()
}

fn quoted_length_of(text: &str, quote: char) -> usize {
    let mut is_escaped = false;
    for (index, character) in text.char_indices().skip(1) {
        if is_escaped {
            is_escaped = false;
            continue;
        }
        if character == '\\' {
            is_escaped = true;
            continue;
        }
        if character == quote {
            return index + character.len_utf8();
        }
    }
    text.len()
}

fn raw_string_length_of(text: &str) -> Option<usize> {
    let after_prefix = text.strip_prefix('r')?;
    let after_hashes = after_prefix.trim_start_matches('#');
    let body = after_hashes.strip_prefix('"')?;
    let hash_count = after_prefix.len() - after_hashes.len();
    let hashes = "#".repeat(hash_count);
    let closing = format!("\"{hashes}");
    let body_start = text.len() - body.len();
    let body_length = end_after(body, &closing);
    Some(body_start + body_length)
}

fn apostrophe_length_of(text: &str) -> usize {
    let mut characters = text.chars().skip(1);
    let first = characters.next();
    let second = characters.next();
    let is_escape = first == Some('\\');
    let is_closed = second == Some('\'');
    let is_character = is_escape || is_closed;
    if is_character {
        return quoted_length_of(text, '\'');
    }
    let name = &text[1..];
    1 + word_length_of(name)
}

fn word_tone_of(word: &str) -> Tone {
    let is_keyword = KEYWORDS.contains(&word);
    let is_number = word.starts_with(|character: char| character.is_ascii_digit());
    let is_quiet = is_keyword || is_number;
    if is_quiet {
        return Tone::Quiet;
    }
    Tone::Name
}

fn piece_of(text: &str) -> (usize, Tone) {
    if text.starts_with("//") {
        let length = text.find('\n').unwrap_or(text.len());
        return (length, Tone::Comment);
    }
    if text.starts_with("/*") {
        return (end_after(text, "*/"), Tone::Comment);
    }
    if text.starts_with('"') {
        return (quoted_length_of(text, '"'), Tone::Quiet);
    }
    if text.starts_with('\'') {
        return (apostrophe_length_of(text), Tone::Quiet);
    }
    if let Some(length) = raw_string_length_of(text) {
        return (length, Tone::Quiet);
    }
    let word_length = word_length_of(text);
    if word_length > 0 {
        let word = &text[..word_length];
        return (word_length, word_tone_of(word));
    }
    let sign_length = text.chars().next().map_or(0, char::len_utf8);
    (sign_length, Tone::Quiet)
}

pub fn runs_of(source: &str) -> Vec<Run<'_>> {
    let mut runs = Vec::new();
    let mut run_start = 0;
    let mut run_tone = Tone::Quiet;
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let (length, piece_tone) = piece_of(rest);
        let is_space = rest.starts_with(char::is_whitespace);
        let is_same_tone = piece_tone == run_tone;
        let joins_run = is_space || is_same_tone;
        if !joins_run {
            let run_text = &source[run_start..at];
            if !run_text.is_empty() {
                runs.push(Run {
                    text: run_text,
                    tone: run_tone,
                });
            }
            run_start = at;
            run_tone = piece_tone;
        }
        at += length;
    }
    runs.push(Run {
        text: &source[run_start..],
        tone: run_tone,
    });
    runs
}
