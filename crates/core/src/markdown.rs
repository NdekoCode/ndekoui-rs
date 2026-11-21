//! Markdown read as ndekoui's chat-markdown reads it with `react-markdown`,
//! GitHub's extensions and `remark-breaks`: headings, paragraphs, lists
//! and task lists, quotes, rules, fenced code, tables, emphasis, strong and
//! struck text, code spans, links, bare web addresses and images. Each line
//! break in a paragraph is a break, as `remark-breaks` makes it. The flavour
//! crates draw the tree with the item's own parts.

mod inline;

pub use inline::inlines_of;

/// How a table column lines its cells up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Align {
    /// No alignment of its own.
    None,
    /// Against the start.
    Left,
    /// In the middle.
    Center,
    /// Against the end.
    Right,
}

impl Align {
    /// The `text-align` the cell's style sets, none when the column has no
    /// alignment.
    pub fn style(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Left => Some("text-align:left"),
            Self::Center => Some("text-align:center"),
            Self::Right => Some("text-align:right"),
        }
    }
}

/// A run of text inside a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    /// Plain text.
    Text(String),
    /// A code span.
    Code(String),
    /// Text between `**`.
    Strong(Vec<Inline>),
    /// Text between `*`.
    Emphasis(Vec<Inline>),
    /// Text between `~~`.
    Delete(Vec<Inline>),
    /// A link, from `[text](href "title")`, `<href>` or a bare address.
    Link {
        /// Where it leads.
        href: String,
        /// Its title, shown on hover.
        title: Option<String>,
        /// What it shows.
        children: Vec<Inline>,
    },
    /// An image.
    Image {
        /// Its address.
        src: String,
        /// Its text alternative.
        alt: String,
        /// Its title.
        title: Option<String>,
    },
    /// A line break.
    Break,
}

/// One item of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// For a task, whether it is done.
    pub checked: Option<bool>,
    /// What the item holds.
    pub blocks: Vec<Block>,
}

/// A block of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// A heading, from 1 to 6.
    Heading {
        /// Its level, 1 for `#`.
        level: u8,
        /// Its text.
        inlines: Vec<Inline>,
    },
    /// A paragraph.
    Paragraph(Vec<Inline>),
    /// Fenced code.
    Code {
        /// The language its fence names.
        language: Option<String>,
        /// The code, without the line break before the closing fence.
        code: String,
    },
    /// A quote.
    Quote(Vec<Block>),
    /// A list.
    List {
        /// Numbered, rather than bulleted.
        is_ordered: bool,
        /// The number of its first item, when it is numbered.
        start: u64,
        /// Its items hold paragraphs rather than bare text.
        is_loose: bool,
        /// Its items.
        items: Vec<ListItem>,
    },
    /// A thematic break.
    Rule,
    /// A table.
    Table {
        /// How each column lines its cells up.
        aligns: Vec<Align>,
        /// The header cells.
        head: Vec<Vec<Inline>>,
        /// The rows of body cells.
        rows: Vec<Vec<Vec<Inline>>>,
    },
}

/// Protocols a link may use; any other is dropped, as `react-markdown`
/// drops `javascript:` and the like.
const SAFE_PROTOCOLS: [&str; 6] = ["http", "https", "irc", "ircs", "mailto", "xmpp"];

/// ASCII characters a link keeps as they are; the others are
/// percent-encoded.
fn is_kept_in_uri(character: char) -> bool {
    let is_listed = "!#$&'()*+,-./:;=?@_~".contains(character);
    character.is_ascii_alphanumeric() || is_listed
}

fn is_percent_escape(characters: &[char], at: usize) -> bool {
    let first = characters
        .get(at + 1)
        .is_some_and(char::is_ascii_alphanumeric);
    let second = characters
        .get(at + 2)
        .is_some_and(char::is_ascii_alphanumeric);
    let is_percent = characters[at] == '%';
    let has_two_characters = first && second;
    is_percent && has_two_characters
}

fn percent_encoded(character: char) -> String {
    let mut buffer = [0_u8; 4];
    let bytes = character.encode_utf8(&mut buffer).as_bytes();
    bytes.iter().map(|byte| format!("%{byte:02X}")).collect()
}

/// A link's address with the characters a URL cannot hold percent-encoded,
/// keeping escapes already there.
fn normalized_uri(value: &str) -> String {
    let characters: Vec<char> = value.chars().collect();
    let mut result = String::new();
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        if is_percent_escape(&characters, at) {
            result.extend(&characters[at..at + 3]);
            at += 3;
            continue;
        }
        let is_kept = character.is_ascii() && is_kept_in_uri(character);
        if is_kept {
            result.push(character);
        } else {
            result.push_str(&percent_encoded(character));
        }
        at += 1;
    }
    result
}

/// `url` when it is relative or uses a safe protocol, else nothing.
pub fn safe_url_of(url: &str) -> String {
    let Some(colon) = url.find(':') else {
        return url.to_string();
    };
    let ends_before = |mark: char| url.find(mark).is_some_and(|index| index < colon);
    let is_relative = ['/', '?', '#'].into_iter().any(ends_before);
    let protocol = url[..colon].to_ascii_lowercase();
    let is_safe = SAFE_PROTOCOLS.contains(&protocol.as_str());
    if is_relative || is_safe {
        return url.to_string();
    }
    String::new()
}

/// The address a link or an image ends up with.
pub(crate) fn href_of(raw: &str) -> String {
    let normalized = normalized_uri(raw);
    safe_url_of(&normalized)
}

/// Whether a link leads to another site, which opens in a new tab.
pub fn is_external_href(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    let is_protocol_relative = lower.starts_with("//");
    let is_web = lower.starts_with("http://") || lower.starts_with("https://");
    is_protocol_relative || is_web
}

/// The blocks of `markdown`.
pub fn blocks_of(markdown: &str) -> Vec<Block> {
    let normalized = markdown.replace("\r\n", "\n");
    // The line break that ends the text opens no line of its own.
    let content = normalized.strip_suffix('\n').unwrap_or(&normalized);
    let lines: Vec<String> = content.split('\n').map(expanded_tabs).collect();
    parse_blocks(&lines)
}

fn expanded_tabs(line: &str) -> String {
    line.replace('\t', "    ")
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The fence a line opens: its character, its length and its info string.
fn fence_of(line: &str) -> Option<(char, usize, String)> {
    let indent = indent_of(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let marker = rest.chars().next()?;
    let is_fence_character = marker == '`' || marker == '~';
    if !is_fence_character {
        return None;
    }
    let length = rest.chars().take_while(|c| *c == marker).count();
    if length < 3 {
        return None;
    }
    let info = rest[length..].trim().to_string();
    let is_backtick_info = marker == '`' && info.contains('`');
    if is_backtick_info {
        return None;
    }
    Some((marker, length, info))
}

fn closes_fence(line: &str, marker: char, length: usize) -> bool {
    let indent = indent_of(line);
    if indent > 3 {
        return false;
    }
    let rest = line[indent..].trim_end();
    let run = rest.chars().take_while(|c| *c == marker).count();
    let is_only_run = run == rest.chars().count();
    run >= length && is_only_run
}

/// The level and text of an ATX heading.
fn heading_of(line: &str) -> Option<(u8, String)> {
    let indent = indent_of(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let level = rest.chars().take_while(|c| *c == '#').count();
    let is_level = (1..=6).contains(&level);
    if !is_level {
        return None;
    }
    let after = &rest[level..];
    let is_separated = after.is_empty() || after.starts_with(' ');
    if !is_separated {
        return None;
    }
    let text = after.trim();
    let without_closing = text.trim_end_matches('#');
    let closing_is_separate = without_closing.is_empty() || without_closing.ends_with(' ');
    let mut content = text;
    if closing_is_separate {
        content = without_closing.trim_end();
    }
    let level = u8::try_from(level).unwrap_or(6);
    Some((level, content.to_string()))
}

fn is_rule(line: &str) -> bool {
    let indent = indent_of(line);
    if indent > 3 {
        return false;
    }
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(marker) = compact.chars().next() else {
        return false;
    };
    let is_marker = matches!(marker, '-' | '*' | '_');
    let is_uniform = compact.chars().all(|c| c == marker);
    let count = compact.chars().count();
    let is_long_enough = count >= 3;
    let is_rule_marker = is_marker && is_uniform;
    is_rule_marker && is_long_enough
}

fn quote_content_of(line: &str) -> Option<String> {
    let indent = indent_of(line);
    if indent > 3 {
        return None;
    }
    let rest = line[indent..].strip_prefix('>')?;
    let content = rest.strip_prefix(' ').unwrap_or(rest);
    Some(content.to_string())
}

/// A list item's marker: whether it is numbered, its number, its bullet or
/// delimiter, and the column its content starts at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Marker {
    is_ordered: bool,
    number: u64,
    symbol: char,
    indent: usize,
    content_offset: usize,
}

fn marker_of(line: &str) -> Option<Marker> {
    let indent = indent_of(line);
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let first = rest.chars().next()?;
    let is_bullet = matches!(first, '-' | '+' | '*');
    let (is_ordered, number, symbol, marker_length) = match is_bullet {
        true => (false, 1, first, 1),
        false => {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            let digit_count = digits.len();
            let is_number = (1..=9).contains(&digit_count);
            if !is_number {
                return None;
            }
            let delimiter = rest[digit_count..].chars().next()?;
            let is_delimiter = delimiter == '.' || delimiter == ')';
            if !is_delimiter {
                return None;
            }
            let number = digits.parse().ok()?;
            (true, number, delimiter, digit_count + 1)
        }
    };
    let after = &rest[marker_length..];
    let spaces = after.len() - after.trim_start_matches(' ').len();
    let is_empty_item = after.trim().is_empty();
    let is_separated = spaces > 0 || is_empty_item;
    if !is_separated {
        return None;
    }
    let mut padding = spaces.clamp(1, 4);
    if spaces > 4 {
        padding = 1;
    }
    if is_empty_item {
        padding = 1;
    }
    let content_offset = indent + marker_length + padding;
    Some(Marker {
        is_ordered,
        number,
        symbol,
        indent,
        content_offset,
    })
}

fn cells_of(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let without_start = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = without_start.strip_suffix('|').unwrap_or(without_start);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut characters = inner.chars().peekable();
    while let Some(character) = characters.next() {
        let escapes_pipe = character == '\\' && characters.peek() == Some(&'|');
        if escapes_pipe {
            cell.push('|');
            characters.next();
            continue;
        }
        if character == '|' {
            cells.push(cell.trim().to_string());
            cell.clear();
            continue;
        }
        cell.push(character);
    }
    cells.push(cell.trim().to_string());
    cells
}

fn align_of(cell: &str) -> Option<Align> {
    let is_dashes = cell.trim_matches(':').chars().all(|c| c == '-');
    let has_dash = cell.contains('-');
    if !is_dashes || !has_dash {
        return None;
    }
    let starts = cell.starts_with(':');
    let ends = cell.ends_with(':');
    let align = match (starts, ends) {
        (true, true) => Align::Center,
        (true, false) => Align::Left,
        (false, true) => Align::Right,
        (false, false) => Align::None,
    };
    Some(align)
}

/// The column alignments of a table's delimiter row.
fn delimiter_row_of(line: &str) -> Option<Vec<Align>> {
    let has_pipe = line.contains('|');
    let has_dash = line.contains('-');
    if !has_pipe && !has_dash {
        return None;
    }
    let cells = cells_of(line);
    cells.iter().map(|cell| align_of(cell)).collect()
}

/// Whether `line` starts a block that ends a paragraph.
fn interrupts_paragraph(line: &str) -> bool {
    let starts_block = fence_of(line).is_some() || heading_of(line).is_some();
    let starts_quote = quote_content_of(line).is_some();
    let marker = marker_of(line);
    let starts_list = marker.is_some_and(|marker| {
        let is_first = !marker.is_ordered || marker.number == 1;
        let content = line.get(marker.content_offset..).unwrap_or_default();
        let has_content = !content.trim().is_empty();
        is_first && has_content
    });
    let starts_rule = is_rule(line);
    starts_block || starts_quote || starts_list || starts_rule
}

fn parse_blocks(lines: &[String]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        if is_blank(line) {
            at += 1;
            continue;
        }
        if let Some((marker, length, info)) = fence_of(line) {
            at = parse_fence(lines, at, marker, length, info, &mut blocks);
            continue;
        }
        if indent_of(line) >= 4 {
            at = parse_indented_code(lines, at, &mut blocks);
            continue;
        }
        if let Some((level, text)) = heading_of(line) {
            let inlines = inlines_of(&text);
            blocks.push(Block::Heading { level, inlines });
            at += 1;
            continue;
        }
        if is_rule(line) {
            blocks.push(Block::Rule);
            at += 1;
            continue;
        }
        if quote_content_of(line).is_some() {
            at = parse_quote(lines, at, &mut blocks);
            continue;
        }
        if let Some(marker) = marker_of(line) {
            at = parse_list(lines, at, marker, &mut blocks);
            continue;
        }
        let next = lines.get(at + 1);
        let aligns = next.and_then(|next| delimiter_row_of(next));
        let header_cells = cells_of(line);
        let starts_table = aligns
            .as_ref()
            .is_some_and(|aligns| aligns.len() == header_cells.len());
        let has_pipe = line.contains('|');
        if starts_table && has_pipe {
            at = parse_table(lines, at, aligns.unwrap_or_default(), &mut blocks);
            continue;
        }
        at = parse_paragraph(lines, at, &mut blocks);
    }
    blocks
}

fn parse_fence(
    lines: &[String],
    start: usize,
    marker: char,
    length: usize,
    info: String,
    blocks: &mut Vec<Block>,
) -> usize {
    let fence_indent = indent_of(&lines[start]);
    let mut code_lines = Vec::new();
    let mut at = start + 1;
    while at < lines.len() {
        let line = &lines[at];
        if closes_fence(line, marker, length) {
            at += 1;
            break;
        }
        let removable = indent_of(line).min(fence_indent);
        code_lines.push(line[removable..].to_string());
        at += 1;
    }
    let language = info.split_whitespace().next().map(str::to_string);
    let code = code_lines.join("\n");
    blocks.push(Block::Code { language, code });
    at
}

/// Code indented by four spaces, which carries no language.
fn parse_indented_code(lines: &[String], start: usize, blocks: &mut Vec<Block>) -> usize {
    let mut code_lines: Vec<&str> = Vec::new();
    let mut at = start;
    while at < lines.len() {
        let line = &lines[at];
        let is_inside = is_blank(line) || indent_of(line) >= 4;
        if !is_inside {
            break;
        }
        let content = line.get(4..).unwrap_or_default();
        code_lines.push(content);
        at += 1;
    }
    let trailing_blanks = code_lines
        .iter()
        .rev()
        .take_while(|line| is_blank(line))
        .count();
    let kept = code_lines.len() - trailing_blanks;
    code_lines.truncate(kept);
    let code = code_lines.join("\n");
    blocks.push(Block::Code {
        language: None,
        code,
    });
    at
}

fn parse_quote(lines: &[String], start: usize, blocks: &mut Vec<Block>) -> usize {
    let mut content = Vec::new();
    let mut at = start;
    while at < lines.len() {
        let line = &lines[at];
        if let Some(inner) = quote_content_of(line) {
            content.push(inner);
            at += 1;
            continue;
        }
        let starts_item = marker_of(line).is_some();
        let continues_text = !is_blank(line) && !interrupts_paragraph(line);
        let is_lazy = continues_text && !starts_item;
        let previous_is_text = content.last().is_some_and(|last: &String| !is_blank(last));
        if is_lazy && previous_is_text {
            content.push(line.clone());
            at += 1;
            continue;
        }
        break;
    }
    let inner = parse_blocks(&content);
    blocks.push(Block::Quote(inner));
    at
}

fn same_list(first: Marker, other: Marker) -> bool {
    let same_kind = first.is_ordered == other.is_ordered;
    let same_symbol = first.symbol == other.symbol;
    same_kind && same_symbol
}

/// A task item's state and the rest of its first line.
fn task_of(first_line: &str) -> (Option<bool>, String) {
    let tasks = [("[ ] ", false), ("[x] ", true), ("[X] ", true)];
    for (prefix, checked) in tasks {
        if let Some(rest) = first_line.strip_prefix(prefix) {
            return (Some(checked), rest.to_string());
        }
    }
    (None, first_line.to_string())
}

fn parse_list(lines: &[String], start: usize, first: Marker, blocks: &mut Vec<Block>) -> usize {
    let mut items = Vec::new();
    let mut is_loose = false;
    let mut at = start;
    while at < lines.len() {
        let Some(marker) = marker_of(&lines[at]) else {
            break;
        };
        let belongs = same_list(first, marker);
        if !belongs {
            break;
        }
        let first_line = lines[at].get(marker.content_offset..).unwrap_or_default();
        let (checked, first_text) = task_of(first_line);
        let mut content = vec![first_text];
        at += 1;
        let mut blank_run = 0;
        while at < lines.len() {
            let line = &lines[at];
            if is_blank(line) {
                blank_run += 1;
                content.push(String::new());
                at += 1;
                continue;
            }
            let indent = indent_of(line);
            let is_inside = indent >= marker.content_offset;
            if is_inside {
                blank_run = 0;
                content.push(line[marker.content_offset..].to_string());
                at += 1;
                continue;
            }
            // Below the item's content, a marker always starts another item
            // or another list, whatever its number.
            let starts_item = marker_of(line).is_some();
            if starts_item {
                break;
            }
            let previous_is_text = content.last().is_some_and(|last| !is_blank(last));
            let follows_text = blank_run == 0 && previous_is_text;
            let is_lazy = follows_text && !interrupts_paragraph(line);
            if is_lazy {
                content.push(line.trim_start().to_string());
                at += 1;
                continue;
            }
            break;
        }
        let trailing_blanks = content
            .iter()
            .rev()
            .take_while(|line| is_blank(line))
            .count();
        let kept = content.len() - trailing_blanks;
        content.truncate(kept);
        let next_is_item = lines
            .get(at)
            .and_then(|line| marker_of(line))
            .is_some_and(|next| same_list(first, next));
        let separates_items = trailing_blanks > 0 && next_is_item;
        let has_inner_gap = has_gap_between_blocks(&content);
        if separates_items || has_inner_gap {
            is_loose = true;
        }
        let item_blocks = parse_blocks(&content);
        items.push(ListItem {
            checked,
            blocks: item_blocks,
        });
        let continues = trailing_blanks == 0 || next_is_item;
        if !continues {
            break;
        }
    }
    blocks.push(Block::List {
        is_ordered: first.is_ordered,
        start: first.number,
        is_loose,
        items,
    });
    at
}

/// Whether two blocks of an item sit apart, with a blank line between
/// them, which makes its list loose.
fn has_gap_between_blocks(content: &[String]) -> bool {
    let mut has_seen_text = false;
    let mut has_gap = false;
    let mut is_in_fence = false;
    for line in content {
        let opens_or_closes = fence_of(line).is_some();
        if opens_or_closes {
            is_in_fence = !is_in_fence;
        }
        if is_in_fence {
            continue;
        }
        let blank = is_blank(line);
        let is_nested_list = marker_of(line).is_some();
        let ends_gap = has_gap && !blank && has_seen_text;
        if ends_gap && !is_nested_list {
            return true;
        }
        if blank {
            has_gap = has_seen_text;
            continue;
        }
        has_gap = false;
        has_seen_text = true;
    }
    false
}

fn parse_table(
    lines: &[String],
    start: usize,
    aligns: Vec<Align>,
    blocks: &mut Vec<Block>,
) -> usize {
    let column_count = aligns.len();
    let head_cells = cells_of(&lines[start]);
    let head = head_cells.iter().map(|cell| inlines_of(cell)).collect();
    let mut rows = Vec::new();
    let mut at = start + 2;
    while at < lines.len() {
        let line = &lines[at];
        let ends = is_blank(line) || interrupts_paragraph(line);
        if ends {
            break;
        }
        let mut cells = cells_of(line);
        cells.resize(column_count, String::new());
        let row = cells.iter().map(|cell| inlines_of(cell)).collect();
        rows.push(row);
        at += 1;
    }
    blocks.push(Block::Table { aligns, head, rows });
    at
}

fn setext_level_of(line: &str) -> Option<u8> {
    let trimmed = line.trim();
    let indent = indent_of(line);
    if indent > 3 {
        return None;
    }
    let is_equals = !trimmed.is_empty() && trimmed.chars().all(|c| c == '=');
    if is_equals {
        return Some(1);
    }
    let is_dashes = !trimmed.is_empty() && trimmed.chars().all(|c| c == '-');
    if is_dashes {
        return Some(2);
    }
    None
}

fn parse_paragraph(lines: &[String], start: usize, blocks: &mut Vec<Block>) -> usize {
    let mut text_lines: Vec<&str> = vec![lines[start].trim_start()];
    let mut at = start + 1;
    while at < lines.len() {
        let line = &lines[at];
        if let Some(level) = setext_level_of(line) {
            let text = text_lines.join("\n");
            let inlines = inlines_of(text.trim_end());
            blocks.push(Block::Heading { level, inlines });
            return at + 1;
        }
        let ends = is_blank(line) || interrupts_paragraph(line);
        if ends {
            break;
        }
        text_lines.push(line.trim_start());
        at += 1;
    }
    let text = text_lines.join("\n");
    let inlines = inlines_of(text.trim_end());
    blocks.push(Block::Paragraph(inlines));
    at
}
