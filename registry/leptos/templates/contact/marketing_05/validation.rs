//! The values of the contact form and the checks they pass before it sends.

/// The fewest characters a message takes, once trimmed.
pub const MESSAGE_MIN_LENGTH: u32 = 20;

/// The most characters a message takes.
pub const MESSAGE_MAX_LENGTH: u32 = 1000;

/// A field of the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactField {
    Name,
    Email,
    Company,
    TeamSize,
    Message,
}

/// The fields in the order the form reads them, which picks the first one
/// to fix.
const FIELD_ORDER: [ContactField; 5] = [
    ContactField::Name,
    ContactField::Email,
    ContactField::Company,
    ContactField::TeamSize,
    ContactField::Message,
];

/// What the person typed and picked. The default is the empty form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactValues {
    pub name: String,
    pub email: String,
    pub company: String,
    pub team_size: String,
    pub message: String,
}

impl ContactValues {
    /// The values with `field` set to `value`.
    pub fn with_value(&self, field: ContactField, value: String) -> Self {
        let mut next = self.clone();
        match field {
            ContactField::Name => next.name = value,
            ContactField::Email => next.email = value,
            ContactField::Company => next.company = value,
            ContactField::TeamSize => next.team_size = value,
            ContactField::Message => next.message = value,
        }
        next
    }
}

/// The message of each field that fails its check. The company is
/// optional, so it never fails.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContactErrors {
    pub name: Option<String>,
    pub email: Option<String>,
    pub team_size: Option<String>,
    pub message: Option<String>,
}

impl ContactErrors {
    fn has(&self, field: ContactField) -> bool {
        match field {
            ContactField::Name => self.name.is_some(),
            ContactField::Email => self.email.is_some(),
            ContactField::Company => false,
            ContactField::TeamSize => self.team_size.is_some(),
            ContactField::Message => self.message.is_some(),
        }
    }
}

/// The length of `text` as the browser counts it, in UTF-16 units.
pub fn utf16_length(text: &str) -> u32 {
    let count = text.encode_utf16().count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn is_blank(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.is_empty()
}

fn is_inner_dot(index: usize, letter: char, last: usize) -> bool {
    let is_dot = letter == '.';
    let has_before = index > 0;
    let has_after = index < last;
    is_dot && has_before && has_after
}

/// Whether `domain` has a dot with something on each side of it.
fn has_inner_dot(domain: &str) -> bool {
    let last = domain.len().saturating_sub(1);
    let mut letters = domain.char_indices();
    letters.any(|(index, letter)| is_inner_dot(index, letter, last))
}

/// Whether `text` reads as an address: no space, one `@` with something
/// before it, and a dot inside what follows, as React's
/// `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`.
fn is_email_shaped(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    if local.is_empty() {
        return false;
    }
    if domain.contains('@') {
        return false;
    }
    has_inner_dot(domain)
}

fn name_error_of(value: &str) -> Option<String> {
    if is_blank(value) {
        return Some("Enter your name so we know who to answer".to_string());
    }
    None
}

fn email_error_of(value: &str) -> Option<String> {
    if is_blank(value) {
        return Some("Enter your work email".to_string());
    }
    let trimmed = value.trim();
    let is_shaped = is_email_shaped(trimmed);
    if !is_shaped {
        return Some("Check the address, it should look like name@company.com".to_string());
    }
    None
}

fn team_size_error_of(value: &str) -> Option<String> {
    if is_blank(value) {
        return Some("Pick the size of your team".to_string());
    }
    None
}

fn message_error_of(value: &str) -> Option<String> {
    let trimmed = value.trim();
    let length = utf16_length(trimmed);
    let is_too_short = length < MESSAGE_MIN_LENGTH;
    if is_too_short {
        let message = format!("Tell us a little more, at least {MESSAGE_MIN_LENGTH} characters");
        return Some(message);
    }
    let is_too_long = length > MESSAGE_MAX_LENGTH;
    if is_too_long {
        return Some("Keep the message under 1,000 characters".to_string());
    }
    None
}

/// What fails in `values`.
pub fn errors_of(values: &ContactValues) -> ContactErrors {
    let name = name_error_of(&values.name);
    let email = email_error_of(&values.email);
    let team_size = team_size_error_of(&values.team_size);
    let message = message_error_of(&values.message);
    ContactErrors {
        name,
        email,
        team_size,
        message,
    }
}

/// The first field to fix, if any.
pub fn first_invalid_field_of(errors: &ContactErrors) -> Option<ContactField> {
    let mut fields = FIELD_ORDER.into_iter();
    fields.find(|field| errors.has(*field))
}

/// The first word of the name.
pub fn first_name_of(name: &str) -> &str {
    let trimmed = name.trim();
    let mut words = trimmed.split(' ');
    let first = words.next();
    first.unwrap_or_default()
}
