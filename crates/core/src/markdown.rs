//! Markdown read as ndekoui's chat-markdown reads it with `react-markdown`,
//! GitHub's extensions and `remark-breaks`: the runs of text inside a
//! block, with emphasis, strong and struck text, code spans, links, bare
//! web addresses and images. Each line break in a paragraph is a break, as
//! `remark-breaks` makes it. The flavour crates draw the tree with the
//! item's own parts.

mod inline;

pub use inline::inlines_of;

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
