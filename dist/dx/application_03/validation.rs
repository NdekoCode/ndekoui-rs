use std::collections::BTreeMap;

use super::data::{ProfileField, ProfileSectionId, ProfileValues};

/// The errors shown under the fields, by field.
pub type ProfileErrors = BTreeMap<ProfileField, String>;

const USERNAME_MIN_LENGTH: usize = 3;

const USERNAME_MAX_LENGTH: usize = 24;

const PHONE_MIN_DIGITS: usize = 7;

const FIELD_ORDER: [ProfileField; 7] = [
    "photo", "name", "username", "title", "bio", "email", "phone",
];

/// The section a field sits in, so saving can open it.
pub fn field_section_of(field: ProfileField) -> ProfileSectionId {
    match field {
        "email" | "phone" | "showEmail" => "contact",
        "language" | "timeZone" | "weekStart" | "timeFormat" => "region",
        _ => "profile",
    }
}

fn is_username_character(character: char) -> bool {
    let is_lowercase = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_hyphen = character == '-';
    is_lowercase || is_digit || is_hyphen
}

/// `^[a-z0-9-]{3,24}$`.
fn username_matches(username: &str) -> bool {
    let length = username.chars().count();
    let is_long_enough = length >= USERNAME_MIN_LENGTH;
    let is_short_enough = length <= USERNAME_MAX_LENGTH;
    let has_allowed_characters = username.chars().all(is_username_character);
    is_long_enough && is_short_enough && has_allowed_characters
}

fn is_address_character(character: char) -> bool {
    let is_space = character.is_whitespace();
    let is_at = character == '@';
    !is_space && !is_at
}

/// A dot with at least one character on each side.
fn has_inner_dot(domain: &str) -> bool {
    let characters: Vec<char> = domain.chars().collect();
    let count = characters.len();
    for (index, character) in characters.iter().enumerate() {
        let is_dot = *character == '.';
        let is_inner = index > 0 && index + 1 < count;
        if is_dot && is_inner {
            return true;
        }
    }
    false
}

/// `^[^\s@]+@[^\s@]+\.[^\s@]+$`.
fn email_matches(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    let is_local_valid = !local.is_empty() && local.chars().all(is_address_character);
    let is_domain_clean = domain.chars().all(is_address_character);
    let has_dot = has_inner_dot(domain);
    is_local_valid && is_domain_clean && has_dot
}

fn is_phone_character(character: char) -> bool {
    let is_digit = character.is_ascii_digit();
    let is_space = character.is_whitespace();
    let is_punctuation = matches!(character, '(' | ')' | '.' | '-');
    is_digit || is_space || is_punctuation
}

/// `^\+?[\d\s().-]+$`.
fn has_phone_characters(phone: &str) -> bool {
    let rest = phone.strip_prefix('+').unwrap_or(phone);
    let has_body = !rest.is_empty();
    let is_clean = rest.chars().all(is_phone_character);
    has_body && is_clean
}

fn digit_count_of(text: &str) -> usize {
    let digits = text.chars().filter(char::is_ascii_digit);
    digits.count()
}

fn phone_error_of(phone: &str) -> Option<String> {
    let trimmed = phone.trim();
    if trimmed.is_empty() {
        return None;
    }
    let has_allowed_characters = has_phone_characters(trimmed);
    let digit_count = digit_count_of(trimmed);
    let has_enough_digits = digit_count >= PHONE_MIN_DIGITS;
    let is_valid = has_allowed_characters && has_enough_digits;
    if is_valid {
        return None;
    }
    let message = "Enter a phone number with its country code, such as +234 803 555 0142";
    Some(message.to_string())
}

pub fn errors_of(values: &ProfileValues) -> ProfileErrors {
    let mut errors = ProfileErrors::new();
    let name = values.name.trim();
    let email = values.email.trim();
    let is_username_valid = username_matches(&values.username);
    let has_email = !email.is_empty();
    let is_email_valid = email_matches(email);
    let is_email_malformed = has_email && !is_email_valid;
    let phone_error = phone_error_of(&values.phone);
    if name.is_empty() {
        errors.insert("name", "Enter your full name".to_string());
    }
    if !is_username_valid {
        let message = "Use 3 to 24 lowercase letters, digits or hyphens";
        errors.insert("username", message.to_string());
    }
    if !has_email {
        let message = "Enter the email address you sign in with";
        errors.insert("email", message.to_string());
    }
    if is_email_malformed {
        let message = "Enter an email like name@company.com";
        errors.insert("email", message.to_string());
    }
    if let Some(message) = phone_error {
        errors.insert("phone", message);
    }
    errors
}

pub fn first_error_field_of(errors: &ProfileErrors) -> Option<ProfileField> {
    let field = FIELD_ORDER
        .iter()
        .find(|candidate| errors.contains_key(*candidate));
    field.copied()
}

pub fn error_count_of(errors: &ProfileErrors) -> usize {
    errors.len()
}

/// The errors without the one of `field`, or nothing when it had none, so nothing changes.
pub fn without_error(errors: &ProfileErrors, field: ProfileField) -> Option<ProfileErrors> {
    let has_error = errors.contains_key(field);
    if !has_error {
        return None;
    }
    let mut next = errors.clone();
    next.remove(field);
    Some(next)
}
