use std::collections::BTreeMap;

use super::data::{Fields, StepId};

/// The fields a step checks, in the order they are read: the first one with
/// an error is the one that is said and focused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FieldName {
    Name,
    Slug,
    Source,
    Connection,
    Invites,
}

impl FieldName {
    /// The mark of the field's control, `data-field` in the markup.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Slug => "slug",
            Self::Source => "source",
            Self::Connection => "connection",
            Self::Invites => "invites",
        }
    }
}

/// The message of each field at fault, read in the order of `FieldName`.
pub type Errors = BTreeMap<FieldName, String>;

const SHORTEST_NAME: usize = 2;

const SHORTEST_SLUG: usize = 3;

fn is_slug_character(character: char) -> bool {
    let is_lowercase = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    is_lowercase || is_digit
}

fn is_slug_word(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    word.chars().all(is_slug_character)
}

/// Lowercase letters and numbers, in words joined by single hyphens.
fn is_slug(text: &str) -> bool {
    let mut words = text.split('-');
    words.all(is_slug_word)
}

/// A space, a comma or a semicolon ends an address.
pub fn is_separator(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_comma = character == ',';
    let is_semicolon = character == ';';
    is_space || is_comma || is_semicolon
}

/// Solway Books becomes solway-books: what an address can hold, and nothing
/// else.
pub fn slug_of(name: &str) -> String {
    let lowered = name.to_lowercase();
    let words = lowered.split(|character: char| !is_slug_character(character));
    let kept = words.filter(|word| !word.is_empty());
    let kept: Vec<&str> = kept.collect();
    kept.join("-")
}

/// One @ with something before it, and a dot inside what follows. Read by
/// hand, piece by piece, so a long pasted text can never make the check
/// slow.
fn is_email(text: &str) -> bool {
    let Some(at) = text.find('@') else {
        return false;
    };
    let last_at = text.rfind('@');
    let has_one_at = at > 0 && last_at == Some(at);
    if !has_one_at {
        return false;
    }
    let domain = &text[at + 1..];
    let Some(dot) = domain.rfind('.') else {
        return false;
    };
    let last_place = domain.len() - 1;
    dot > 0 && dot < last_place
}

/// The length as JavaScript counts it, in UTF-16 units.
fn length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

fn name_error_of(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if length_of(trimmed) < SHORTEST_NAME {
        return Some(String::from("Enter a name of at least 2 characters"));
    }
    None
}

fn slug_error_of(slug: &str) -> Option<String> {
    if slug.is_empty() {
        return Some(String::from("Enter an address for the workspace"));
    }
    if !is_slug(slug) {
        return Some(String::from(
            "Use lowercase letters, numbers and single hyphens",
        ));
    }
    if slug.len() < SHORTEST_SLUG {
        return Some(String::from("Use at least 3 characters"));
    }
    None
}

fn workspace_errors_of(fields: &Fields) -> Errors {
    let mut errors = Errors::new();
    if let Some(message) = name_error_of(&fields.name) {
        errors.insert(FieldName::Name, message);
    }
    if let Some(message) = slug_error_of(&fields.slug) {
        errors.insert(FieldName::Slug, message);
    }
    errors
}

fn one_error(field: FieldName, message: &str) -> Errors {
    let mut errors = Errors::new();
    errors.insert(field, message.to_string());
    errors
}

fn source_errors_of(fields: &Fields) -> Errors {
    if fields.source.is_none() {
        return one_error(FieldName::Source, "Pick a source, or skip this step");
    }
    let connection = fields.connection.trim();
    if connection.is_empty() {
        return one_error(FieldName::Connection, "Name this connection");
    }
    Errors::new()
}

fn team_errors_of(fields: &Fields) -> Errors {
    if fields.invites.is_empty() {
        return one_error(
            FieldName::Invites,
            "Add at least one address, or skip this step",
        );
    }
    Errors::new()
}

/// What keeps a step from being left with Next. The review step has nothing
/// to check.
pub fn errors_of(step: StepId, fields: &Fields) -> Errors {
    match step {
        "workspace" => workspace_errors_of(fields),
        "source" => source_errors_of(fields),
        "team" => team_errors_of(fields),
        _ => Errors::new(),
    }
}

/// The first field at fault and its message.
pub fn first_error_of(errors: &Errors) -> Option<(FieldName, String)> {
    let (field, message) = errors.iter().next()?;
    Some((*field, message.clone()))
}

pub struct Committed {
    pub invites: Vec<String>,
    /// What could not be read as an address stays in the box.
    pub invite_draft: String,
    pub error: Option<String>,
}

fn not_an_address_line_of(rejected: &[String]) -> String {
    let first = rejected.first();
    let first = first.map_or("", String::as_str);
    if rejected.len() == 1 {
        return format!("{first} is not an email address");
    }
    let others = rejected.len() - 1;
    format!("{first} and {others} more are not email addresses")
}

/// Turns what the address box holds into addresses: several can be pasted
/// at once, separated by spaces, commas or semicolons. One that is already
/// invited is not added twice.
pub fn committed_invites(fields: &Fields) -> Committed {
    let pieces = fields.invite_draft.split(is_separator);
    let typed = pieces.filter(|piece| !piece.is_empty());
    let mut invites = fields.invites.clone();
    let mut rejected = Vec::new();
    for piece in typed {
        let address = piece.to_lowercase();
        if !is_email(&address) {
            rejected.push(piece.to_string());
            continue;
        }
        if !invites.contains(&address) {
            invites.push(address);
        }
    }
    if rejected.is_empty() {
        return Committed {
            invites,
            invite_draft: String::new(),
            error: None,
        };
    }
    let error = not_an_address_line_of(&rejected);
    Committed {
        invites,
        invite_draft: rejected.join(" "),
        error: Some(error),
    }
}
