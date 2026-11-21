//! The runs of text inside a block: code spans, links, images, bare web
//! addresses, breaks, entities, and emphasis, strong and struck text
//! matched by their delimiter runs.

use super::{Inline, href_of};

/// A run of text, or a run of `*`, `_` or `~` still to be matched.
#[derive(Clone, Debug)]
enum Node {
    Inline(Inline),
    Delimiter {
        marker: char,
        count: usize,
        length: usize,
        can_open: bool,
        can_close: bool,
    },
}

/// Characters a trailing web address gives back to the text after it.
const TRAILING_PUNCTUATION: &str = "!\"'*,.:;?_~";

/// Characters a bare web address may follow.
const ADDRESS_OPENERS: &str = "*_~([]";

fn is_punctuation(character: char) -> bool {
    let is_ascii = character.is_ascii_punctuation();
    let is_other = !character.is_alphanumeric() && !character.is_whitespace();
    is_ascii || is_other
}

fn is_space_or_edge(character: Option<char>) -> bool {
    character.is_none_or(char::is_whitespace)
}

fn is_punctuation_at(character: Option<char>) -> bool {
    character.is_some_and(is_punctuation)
}

/// Whether a delimiter run may open, then whether it may close, from the
/// characters around it.
fn flanking_of(marker: char, before: Option<char>, after: Option<char>) -> (bool, bool) {
    let after_is_space = is_space_or_edge(after);
    let before_is_space = is_space_or_edge(before);
    let after_is_punctuation = is_punctuation_at(after);
    let before_is_punctuation = is_punctuation_at(before);
    let opens_before = before_is_space || before_is_punctuation;
    let closes_after = after_is_space || after_is_punctuation;
    let after_allows_left = !after_is_punctuation || opens_before;
    let before_allows_right = !before_is_punctuation || closes_after;
    let is_left = !after_is_space && after_allows_left;
    let is_right = !before_is_space && before_allows_right;
    if marker != '_' {
        return (is_left, is_right);
    }
    let opens_inside_word = !is_right || before_is_punctuation;
    let closes_inside_word = !is_left || after_is_punctuation;
    let can_open = is_left && opens_inside_word;
    let can_close = is_right && closes_inside_word;
    (can_open, can_close)
}

fn decoded_entity(name: &str) -> Option<String> {
    let named = match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        "copy" => Some('©'),
        "mdash" => Some('—'),
        "ndash" => Some('–'),
        "hellip" => Some('…'),
        _ => None,
    };
    if let Some(character) = named {
        return Some(character.to_string());
    }
    let number = name.strip_prefix('#')?;
    let hex = number
        .strip_prefix('x')
        .or_else(|| number.strip_prefix('X'));
    let code = match hex {
        Some(digits) => u32::from_str_radix(digits, 16).ok()?,
        None => number.parse().ok()?,
    };
    let character = char::from_u32(code)?;
    Some(character.to_string())
}

struct Scanner<'a> {
    characters: &'a [char],
    at: usize,
    nodes: Vec<Node>,
    text: String,
}

impl Scanner<'_> {
    fn peek(&self, offset: usize) -> Option<char> {
        self.characters.get(self.at + offset).copied()
    }

    fn before(&self) -> Option<char> {
        let index = self.at.checked_sub(1)?;
        self.characters.get(index).copied()
    }

    fn flush(&mut self) {
        if self.text.is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.text);
        self.nodes.push(Node::Inline(Inline::Text(text)));
    }

    fn push_inline(&mut self, inline: Inline) {
        self.flush();
        self.nodes.push(Node::Inline(inline));
    }

    fn rest_from(&self, start: usize) -> String {
        self.characters[start..].iter().collect()
    }

    fn scan(&mut self) {
        while let Some(character) = self.peek(0) {
            let handled = match character {
                '\\' => self.escape(),
                '`' => self.code_span(),
                '!' => self.image(),
                '[' => self.link(),
                '<' => self.angle_link(),
                '\n' => self.line_break(),
                '&' => self.entity(),
                '*' | '_' | '~' => self.delimiter(character),
                'h' | 'w' => self.bare_link(),
                '@' => self.email(),
                _ => false,
            };
            if handled {
                continue;
            }
            self.text.push(character);
            self.at += 1;
        }
        self.flush();
    }

    fn escape(&mut self) -> bool {
        let Some(next) = self.peek(1) else {
            return false;
        };
        if next == '\n' {
            self.trim_trailing_spaces();
            self.push_inline(Inline::Break);
            self.at += 2;
            return true;
        }
        if !next.is_ascii_punctuation() {
            return false;
        }
        self.text.push(next);
        self.at += 2;
        true
    }

    fn trim_trailing_spaces(&mut self) {
        let kept = self.text.trim_end_matches(' ').len();
        self.text.truncate(kept);
    }

    fn line_break(&mut self) -> bool {
        self.trim_trailing_spaces();
        self.push_inline(Inline::Break);
        self.at += 1;
        let spaces = self.characters[self.at..]
            .iter()
            .take_while(|c| **c == ' ')
            .count();
        self.at += spaces;
        true
    }

    fn run_length(&self, start: usize, marker: char) -> usize {
        self.characters[start..]
            .iter()
            .take_while(|c| **c == marker)
            .count()
    }

    fn code_span(&mut self) -> bool {
        let start = self.at;
        let length = self.run_length(start, '`');
        let mut at = start + length;
        while at < self.characters.len() {
            let is_tick = self.characters[at] == '`';
            if !is_tick {
                at += 1;
                continue;
            }
            let run = self.run_length(at, '`');
            if run != length {
                at += run;
                continue;
            }
            let content: String = self.characters[start + length..at].iter().collect();
            let code = code_span_text(&content);
            self.push_inline(Inline::Code(code));
            self.at = at + run;
            return true;
        }
        self.text.extend(std::iter::repeat_n('`', length));
        self.at = start + length;
        true
    }

    /// The index of the `]` that closes the label opening at `start`.
    fn label_end(&self, start: usize) -> Option<usize> {
        let mut depth = 0usize;
        let mut at = start;
        while at < self.characters.len() {
            let character = self.characters[at];
            if character == '\\' {
                at += 2;
                continue;
            }
            if character == '`' {
                let run = self.run_length(at, '`');
                at += run;
                continue;
            }
            if character == '[' {
                depth += 1;
            }
            if character == ']' {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            at += 1;
        }
        None
    }

    /// The destination and title after a label, with the index after the
    /// closing parenthesis.
    fn destination_after(&self, close: usize) -> Option<(String, Option<String>, usize)> {
        let opens = self.characters.get(close + 1) == Some(&'(');
        if !opens {
            return None;
        }
        let rest = self.rest_from(close + 2);
        let mut depth = 0usize;
        let mut end = None;
        for (offset, character) in rest.char_indices() {
            if character == '(' {
                depth += 1;
            }
            if character == ')' {
                if depth == 0 {
                    end = Some(offset);
                    break;
                }
                depth -= 1;
            }
        }
        let end = end?;
        let inside = rest[..end].trim();
        let consumed = rest[..end].chars().count();
        let (destination, title) = split_title(inside);
        let destination = destination.trim_start_matches('<').trim_end_matches('>');
        let destination = unescaped(destination);
        let title = title.map(|title| unescaped(&title));
        Some((destination, title, close + 2 + consumed + 1))
    }

    fn image(&mut self) -> bool {
        let opens = self.peek(1) == Some('[');
        if !opens {
            return false;
        }
        let Some(close) = self.label_end(self.at + 1) else {
            return false;
        };
        let Some((src, title, next)) = self.destination_after(close) else {
            return false;
        };
        let label: String = self.characters[self.at + 2..close].iter().collect();
        let alt = plain_text_of(&inlines_of(&label));
        let src = href_of(&src);
        self.push_inline(Inline::Image { src, alt, title });
        self.at = next;
        true
    }

    fn link(&mut self) -> bool {
        let Some(close) = self.label_end(self.at) else {
            return false;
        };
        let Some((href, title, next)) = self.destination_after(close) else {
            return false;
        };
        let label: String = self.characters[self.at + 1..close].iter().collect();
        let children = inlines_of(&label);
        let href = href_of(&href);
        self.push_inline(Inline::Link {
            href,
            title,
            children,
        });
        self.at = next;
        true
    }

    fn angle_link(&mut self) -> bool {
        let rest = self.rest_from(self.at + 1);
        let Some(end) = rest.find('>') else {
            return false;
        };
        let inside = &rest[..end];
        let has_space = inside.contains(char::is_whitespace);
        let scheme_end = inside.find(':');
        let is_url = scheme_end.is_some_and(|scheme_end| {
            let scheme = &inside[..scheme_end];
            let is_long_enough = scheme.len() >= 2;
            let has_scheme_characters = scheme.chars().all(is_scheme_part);
            let is_scheme = is_long_enough && has_scheme_characters;
            is_scheme && !has_space
        });
        let has_at = inside.contains('@');
        let has_colon = inside.contains(':');
        let is_email = has_at && !has_space && !has_colon;
        if !is_url && !is_email {
            return false;
        }
        let mut href = href_of(inside);
        if is_email {
            href = href_of(&format!("mailto:{inside}"));
        }
        let children = vec![Inline::Text(inside.to_string())];
        self.push_inline(Inline::Link {
            href,
            title: None,
            children,
        });
        self.at += inside.chars().count() + 2;
        true
    }

    fn bare_link(&mut self) -> bool {
        let before = self.before();
        let starts_word = before.is_none_or(|c| c.is_whitespace() || ADDRESS_OPENERS.contains(c));
        if !starts_word {
            return false;
        }
        let rest = self.rest_from(self.at);
        let prefixes = ["https://", "http://", "www."];
        let Some(prefix) = prefixes.iter().find(|prefix| rest.starts_with(*prefix)) else {
            return false;
        };
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '<')
            .unwrap_or(rest.len());
        let mut address = &rest[..end];
        address = trimmed_address(address);
        let is_too_short = address.len() <= prefix.len();
        if is_too_short {
            return false;
        }
        let mut href = href_of(address);
        if *prefix == "www." {
            href = href_of(&format!("http://{address}"));
        }
        let children = vec![Inline::Text(address.to_string())];
        self.push_inline(Inline::Link {
            href,
            title: None,
            children,
        });
        self.at += address.chars().count();
        true
    }

    /// An email address in running text, as GitHub links it: the part
    /// before `@` is already in the text being gathered.
    fn email(&mut self) -> bool {
        let local_length = self
            .text
            .chars()
            .rev()
            .take_while(|c| is_email_local_part(*c))
            .count();
        if local_length == 0 {
            return false;
        }
        let local_start = self.text.chars().count() - local_length;
        let before_local = self.text.chars().nth(local_start.wrapping_sub(1));
        let follows_slash = local_start > 0 && before_local == Some('/');
        if follows_slash {
            return false;
        }
        let rest = self.rest_from(self.at + 1);
        let domain_length = rest
            .chars()
            .take_while(|c| is_email_domain_part(*c))
            .count();
        let domain: String = rest.chars().take(domain_length).collect();
        let domain = domain.trim_end_matches('.');
        let is_valid = is_email_domain(domain);
        if !is_valid {
            return false;
        }
        let local: String = self.text.chars().skip(local_start).collect();
        let kept: String = self.text.chars().take(local_start).collect();
        self.text = kept;
        let address = format!("{local}@{domain}");
        let href = href_of(&format!("mailto:{address}"));
        let children = vec![Inline::Text(address)];
        self.push_inline(Inline::Link {
            href,
            title: None,
            children,
        });
        self.at += 1 + domain.chars().count();
        true
    }

    fn entity(&mut self) -> bool {
        let rest = self.rest_from(self.at + 1);
        let Some(end) = rest.find(';') else {
            return false;
        };
        let is_short = end <= 10;
        if !is_short {
            return false;
        }
        let Some(decoded) = decoded_entity(&rest[..end]) else {
            return false;
        };
        self.text.push_str(&decoded);
        self.at += end + 2;
        true
    }

    fn delimiter(&mut self, marker: char) -> bool {
        let count = self.run_length(self.at, marker);
        let is_tilde_run_too_long = marker == '~' && count > 2;
        if is_tilde_run_too_long {
            return false;
        }
        let before = self.before();
        let after = self.characters.get(self.at + count).copied();
        let (can_open, can_close) = flanking_of(marker, before, after);
        self.flush();
        self.nodes.push(Node::Delimiter {
            marker,
            count,
            length: count,
            can_open,
            can_close,
        });
        self.at += count;
        true
    }
}

/// A code span's text: line breaks read as spaces, and one space trimmed
/// from each end when both have one.
fn code_span_text(content: &str) -> String {
    let flat = content.replace('\n', " ");
    let is_padded = flat.starts_with(' ') && flat.ends_with(' ');
    let is_all_spaces = flat.trim().is_empty();
    let is_long_enough = flat.len() >= 2;
    let trims = is_padded && !is_all_spaces && is_long_enough;
    if !trims {
        return flat;
    }
    flat[1..flat.len() - 1].to_string()
}

fn is_scheme_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "+.-".contains(character)
}

fn is_email_local_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "._+-".contains(character)
}

fn is_email_domain_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "._-".contains(character)
}

/// A domain GitHub links an address to: dotted parts that are not empty,
/// the last one ending neither in `-` nor in `_`.
fn is_email_domain(domain: &str) -> bool {
    let has_dot = domain.contains('.');
    let has_empty_part = domain.split('.').any(str::is_empty);
    let ends_badly = domain.ends_with(['-', '_']);
    has_dot && !has_empty_part && !ends_badly
}

/// A link's destination or title with its backslash escapes read.
fn unescaped(text: &str) -> String {
    let mut result = String::new();
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        let next = characters.peek().copied();
        let escapes = character == '\\' && next.is_some_and(|next| next.is_ascii_punctuation());
        if escapes {
            let escaped = characters.next();
            result.extend(escaped);
            continue;
        }
        result.push(character);
    }
    result
}

fn split_title(inside: &str) -> (&str, Option<String>) {
    let quotes = ['"', '\''];
    let ends_quoted = inside.ends_with(quotes);
    if !ends_quoted {
        return (inside, None);
    }
    let Some(quote) = inside.chars().last() else {
        return (inside, None);
    };
    let without_last = &inside[..inside.len() - 1];
    let Some(open) = without_last.rfind(quote) else {
        return (inside, None);
    };
    let destination = without_last[..open].trim_end();
    let has_gap = destination.len() < open;
    if !has_gap {
        return (inside, None);
    }
    let title = without_last[open + 1..].to_string();
    (destination, Some(title))
}

/// A bare address without the punctuation that ends its sentence, nor a
/// closing parenthesis it never opened.
fn trimmed_address(address: &str) -> &str {
    let mut trimmed = address.trim_end_matches(|c| TRAILING_PUNCTUATION.contains(c));
    loop {
        let opens = trimmed.matches('(').count();
        let closes = trimmed.matches(')').count();
        let has_extra_close = trimmed.ends_with(')') && closes > opens;
        if !has_extra_close {
            return trimmed;
        }
        trimmed = &trimmed[..trimmed.len() - 1];
        trimmed = trimmed.trim_end_matches(|c| TRAILING_PUNCTUATION.contains(c));
    }
}

/// The text a reader sees in `inlines`, for an image's alternative.
fn plain_text_of(inlines: &[Inline]) -> String {
    let mut text = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(value) | Inline::Code(value) => text.push_str(value),
            Inline::Strong(children) | Inline::Emphasis(children) | Inline::Delete(children) => {
                text.push_str(&plain_text_of(children));
            }
            Inline::Link { children, .. } => text.push_str(&plain_text_of(children)),
            Inline::Image { alt, .. } => text.push_str(alt),
            Inline::Break => text.push('\n'),
        }
    }
    text
}

fn delimiter_text(marker: char, count: usize) -> Inline {
    let text: String = std::iter::repeat_n(marker, count).collect();
    Inline::Text(text)
}

/// The nodes as runs, an unmatched delimiter read as its text, and
/// neighbouring texts joined.
fn finished(nodes: Vec<Node>) -> Vec<Inline> {
    let mut inlines: Vec<Inline> = Vec::new();
    for node in nodes {
        let inline = match node {
            Node::Inline(inline) => inline,
            Node::Delimiter { marker, count, .. } => delimiter_text(marker, count),
        };
        let is_empty_text = matches!(&inline, Inline::Text(text) if text.is_empty());
        if is_empty_text {
            continue;
        }
        let previous = inlines.last_mut();
        if let (Some(Inline::Text(previous)), Inline::Text(text)) = (previous, &inline) {
            previous.push_str(text);
            continue;
        }
        inlines.push(inline);
    }
    inlines
}

/// The nearest opener before `closer` that can match it.
/// The run lengths and whether either run may both open and close.
struct Pairing {
    opener_length: usize,
    closer_length: usize,
    either_is_both: bool,
}

/// CommonMark's rule of three: a run that may both open and close pairs
/// only when the two lengths do not add up to a multiple of three, unless
/// both are multiples of three.
fn breaks_rule_of_three(pairing: &Pairing) -> bool {
    let sum_is_multiple = (pairing.opener_length + pairing.closer_length).is_multiple_of(3);
    let opener_is_multiple = pairing.opener_length.is_multiple_of(3);
    let closer_is_multiple = pairing.closer_length.is_multiple_of(3);
    let both_are_multiples = opener_is_multiple && closer_is_multiple;
    pairing.either_is_both && sum_is_multiple && !both_are_multiples
}

/// The nearest opener before `closer` that can match it.
fn opener_for(nodes: &[Node], closer: usize) -> Option<usize> {
    let Node::Delimiter {
        marker,
        count: closer_count,
        length: closer_length,
        can_open: closer_opens,
        ..
    } = nodes[closer]
    else {
        return None;
    };
    for index in (0..closer).rev() {
        let Node::Delimiter {
            marker: candidate,
            count,
            length,
            can_open,
            can_close,
        } = nodes[index]
        else {
            continue;
        };
        let is_same_marker = candidate == marker;
        let has_some_left = count > 0;
        let is_candidate = is_same_marker && can_open && has_some_left;
        if !is_candidate {
            continue;
        }
        let tilde_mismatch = marker == '~' && count != closer_count;
        if tilde_mismatch {
            continue;
        }
        let pairing = Pairing {
            opener_length: length,
            closer_length,
            either_is_both: can_close || closer_opens,
        };
        let is_emphasis = marker != '~';
        if is_emphasis && breaks_rule_of_three(&pairing) {
            continue;
        }
        return Some(index);
    }
    None
}

fn wrapped(marker: char, used: usize, children: Vec<Inline>) -> Inline {
    if marker == '~' {
        return Inline::Delete(children);
    }
    if used == 2 {
        return Inline::Strong(children);
    }
    Inline::Emphasis(children)
}

fn reduce_count(node: &mut Node, used: usize) {
    if let Node::Delimiter { count, .. } = node {
        *count -= used;
    }
}

/// Matches delimiter runs into emphasis, strong and struck text.
fn resolved(mut nodes: Vec<Node>) -> Vec<Inline> {
    let mut closer = 0;
    while closer < nodes.len() {
        let Node::Delimiter {
            marker,
            count,
            can_close,
            ..
        } = nodes[closer]
        else {
            closer += 1;
            continue;
        };
        let is_closer = can_close && count > 0;
        if !is_closer {
            closer += 1;
            continue;
        }
        let Some(opener) = opener_for(&nodes, closer) else {
            closer += 1;
            continue;
        };
        let Node::Delimiter {
            count: opener_count,
            ..
        } = nodes[opener]
        else {
            closer += 1;
            continue;
        };
        let both_double = opener_count >= 2 && count >= 2;
        let mut used = 1;
        if both_double || marker == '~' {
            used = count.min(opener_count).min(2);
        }
        let inner: Vec<Node> = nodes.drain(opener + 1..closer).collect();
        let children = finished(inner);
        let wrapper = wrapped(marker, used, children);
        nodes.insert(opener + 1, Node::Inline(wrapper));
        reduce_count(&mut nodes[opener], used);
        reduce_count(&mut nodes[opener + 2], used);
        closer = opener + 2;
    }
    finished(nodes)
}

/// The runs of `text`, a paragraph's or a heading's.
pub fn inlines_of(text: &str) -> Vec<Inline> {
    let characters: Vec<char> = text.chars().collect();
    let mut scanner = Scanner {
        characters: &characters,
        at: 0,
        nodes: Vec::new(),
        text: String::new(),
    };
    scanner.scan();
    resolved(scanner.nodes)
}
