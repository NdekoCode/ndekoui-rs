//! Small readers for CSS text: splitting outside brackets, functions, numbers.

/// Splits on `separator` where no bracket or quote is open. Empty pieces are kept.
pub fn split_outside(text: &str, separator: char) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut depth = 0i32;
    let mut quote = None;
    let mut start = 0;
    for (index, character) in text.char_indices() {
        if let Some(open) = quote {
            if character == open {
                quote = None;
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ if character == separator && depth == 0 => {
                pieces.push(&text[start..index]);
                start = index + character.len_utf8();
            }
            _ => {}
        }
    }
    pieces.push(&text[start..]);
    pieces
}

/// The words of a CSS value: `0 1px rgb(0 0 0)` gives three.
pub fn words(text: &str) -> Vec<&str> {
    let mut words = split_outside(text, ' ');
    words.retain(|word| !word.is_empty());
    words
}

/// `name(arguments)` when the whole text is that one call.
pub fn call(text: &str) -> Option<(&str, &str)> {
    let open = text.find('(')?;
    let name = &text[..open];
    let is_name = name
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-');
    if !is_name {
        return None;
    }
    let close = matching(text, open)?;
    if close + 1 != text.len() {
        return None;
    }
    Some((name, &text[open + 1..close]))
}

/// The place of the bracket that closes the one at `open`.
pub fn matching(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (index, character) in text[open..].char_indices() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(open + index);
        }
    }
    None
}

/// What stands between `[` and `]`, with the underscores Tailwind reads as spaces.
pub fn arbitrary(text: &str) -> Option<String> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    Some(inner.replace('_', " "))
}

/// The value of a class name's last part: `[..]` or `(--x)`.
pub fn free_value(text: &str) -> Option<String> {
    if let Some(value) = arbitrary(text) {
        return Some(value);
    }
    let name = text.strip_prefix('(')?.strip_suffix(')')?;
    let name = name.rsplit(':').next()?;
    let is_variable = name.starts_with("--");
    is_variable.then(|| format!("var({name})"))
}

/// A Rust number: `1.0`, `0.35`, `-4.0`, at most four decimals.
pub fn float(value: f32) -> String {
    let rounded = (f64::from(value) * 10_000.0).round() / 10_000.0;
    let is_zero = rounded == 0.0;
    if is_zero {
        return "0.0".to_string();
    }
    format!("{rounded:?}")
}

/// A Rust format argument, `{percent}` or `{shift:.1}`: its expression.
pub fn argument(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('{')?.strip_suffix('}')?;
    let expression = match format_spec(inner) {
        Some(colon) => &inner[..colon],
        None => inner,
    };
    let expression = expression.trim();
    let is_nested = expression.contains('{');
    let is_empty = expression.is_empty();
    if is_nested || is_empty {
        return None;
    }
    Some(expression)
}

fn format_spec(inner: &str) -> Option<usize> {
    let bytes = inner.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b':' {
            index += 1;
            continue;
        }
        let is_path = bytes.get(index + 1) == Some(&b':');
        if !is_path {
            return Some(index);
        }
        index += 2;
    }
    None
}

/// The expression as an `f32`, in brackets only when it needs them.
pub fn as_f32(expression: &str) -> String {
    cast(expression, "f32")
}

pub fn cast(expression: &str, kind: &str) -> String {
    let is_plain = expression.chars().all(|character| {
        character.is_alphanumeric() || matches!(character, '_' | '.' | ':' | '(' | ')')
    });
    let is_bracketed =
        expression.starts_with('(') && matching(expression, 0) == Some(expression.len() - 1);
    if is_plain || is_bracketed {
        return format!("{expression} as {kind}");
    }
    format!("({expression}) as {kind}")
}
