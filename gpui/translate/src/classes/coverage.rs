//! How much of the real vocabulary has a translation.

use std::collections::HashMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use super::look_of;

const SHOWN: usize = 60;

/// Counts the classes written in the Rust files below `root`, and lists the unknown ones.
pub fn coverage(root: &Path) -> String {
    let mut uses: HashMap<String, usize> = HashMap::new();
    count_in(root, &mut uses);
    let mut classes: Vec<(String, usize)> = uses.into_iter().collect();
    classes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut unknown = Vec::new();
    let mut silent = (0, 0);
    let mut total = 0;
    for (class, count) in &classes {
        total += count;
        let look = look_of(class);
        if !look.unknown.is_empty() {
            unknown.push((class, *count));
            continue;
        }
        let is_silent = look.code == super::START;
        if is_silent {
            silent = (silent.0 + 1, silent.1 + count);
        }
    }
    let unknown_uses: usize = unknown.iter().map(|(_, count)| count).sum();

    let mut report = String::new();
    let distinct = share(classes.len() - unknown.len(), classes.len());
    let weighted = share(total - unknown_uses, total);
    let _ = writeln!(
        report,
        "distinct classes: {} ({distinct} known)",
        classes.len()
    );
    let _ = writeln!(report, "uses: {total} ({weighted} known)");
    let _ = writeln!(
        report,
        "known, with nothing to write in GPUI: {} classes, {} uses",
        silent.0, silent.1
    );
    let _ = writeln!(
        report,
        "unknown: {} classes, {unknown_uses} uses",
        unknown.len()
    );
    for (class, count) in unknown.iter().take(SHOWN) {
        let _ = writeln!(report, "{count:>6}  {class}");
    }
    report
}

fn share(part: usize, whole: usize) -> String {
    let percent = part as f64 * 100.0 / whole.max(1) as f64;
    format!("{percent:.2} %")
}

fn count_in(path: &Path, uses: &mut HashMap<String, usize>) {
    if path.is_dir() {
        let Ok(entries) = fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            count_in(&entry.path(), uses);
        }
        return;
    }
    let is_rust = path.extension().is_some_and(|extension| extension == "rs");
    if !is_rust {
        return;
    }
    let Ok(source) = fs::read_to_string(path) else {
        return;
    };
    for (literal, is_class) in literals(&source) {
        let words: Vec<&str> = literal.split_whitespace().collect();
        let is_class_string = is_class || looks_like_classes(&words);
        if !is_class_string {
            continue;
        }
        for word in words {
            let is_dynamic = word.contains('{') || word.contains('}');
            if !is_dynamic {
                *uses.entry(word.to_string()).or_default() += 1;
            }
        }
    }
}

/// The string literals of a file, and whether each one is the value of a `class` property.
fn literals(source: &str) -> Vec<(String, bool)> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let rest = &source[index..];
        if rest.starts_with("//") {
            index += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        if rest.starts_with("'\"'") {
            index += "'\"'".len();
            continue;
        }
        if bytes[index] != b'"' {
            index += 1;
            while !source.is_char_boundary(index) {
                index += 1;
            }
            continue;
        }
        let is_class = is_class_value(&source[..index]);
        let (text, length) = literal(&source[index + 1..]);
        found.push((text, is_class));
        index += length + 1;
    }
    found
}

fn is_class_value(before: &str) -> bool {
    let before = before.trim_end();
    let before = before.strip_suffix("Some(").unwrap_or(before);
    before.trim_end().ends_with("class:")
}

/// The text up to the closing quote, and how many bytes it takes with it.
fn literal(source: &str) -> (String, usize) {
    let mut text = String::new();
    let mut characters = source.char_indices();
    while let Some((index, character)) = characters.next() {
        if character == '"' {
            return (text, index + 1);
        }
        if character != '\\' {
            text.push(character);
            continue;
        }
        match characters.next() {
            Some((_, '"')) => text.push('"'),
            Some(_) => text.push(' '),
            None => break,
        }
    }
    (text, source.len())
}

/// The classes that are a root alone. The other roots need a value: `min` is a word of a sentence.
const WHOLE: [&str; 20] = [
    "absolute",
    "block",
    "blur",
    "border",
    "flex",
    "grid",
    "group",
    "grow",
    "hidden",
    "inline",
    "outline",
    "peer",
    "relative",
    "ring",
    "rounded",
    "shadow",
    "shrink",
    "sticky",
    "transition",
    "truncate",
];

const ROOTS: [&str; 62] = [
    "absolute",
    "animate",
    "aspect",
    "backdrop",
    "basis",
    "bg",
    "block",
    "blur",
    "border",
    "bottom",
    "col",
    "cursor",
    "divide",
    "duration",
    "ease",
    "end",
    "fill",
    "flex",
    "font",
    "from",
    "gap",
    "grid",
    "group",
    "grow",
    "h",
    "hairline",
    "hidden",
    "inline",
    "inset",
    "items",
    "justify",
    "leading",
    "left",
    "line",
    "m",
    "max",
    "mb",
    "min",
    "ml",
    "mr",
    "mt",
    "mx",
    "my",
    "opacity",
    "outline",
    "overflow",
    "p",
    "pb",
    "pl",
    "pr",
    "pt",
    "px",
    "py",
    "relative",
    "ring",
    "rounded",
    "shadow",
    "shrink",
    "size",
    "text",
    "transition",
    "w",
];

/// Several words, half of them shaped like classes. A lone word is an identifier more often.
fn looks_like_classes(words: &[&str]) -> bool {
    let is_lone = words.len() < 2;
    let is_style = words
        .iter()
        .any(|word| word.ends_with(':') || word.ends_with(';') || word.contains('='));
    if is_lone || is_style {
        return false;
    }
    let alike = words.iter().filter(|word| has_root(word)).count();
    alike * 2 >= words.len()
}

fn has_root(word: &str) -> bool {
    let utility = word.rsplit(':').next().unwrap_or(word);
    let utility = utility.trim_start_matches('-');
    match utility.split_once('-') {
        Some((root, _)) => ROOTS.contains(&root),
        None => WHOLE.contains(&utility),
    }
}
