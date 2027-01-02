#![allow(dead_code, reason = "a page uses only some of the rules")]

const PASSWORD_MIN_LENGTH: usize = 10;

pub const RULE_COUNT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PasswordRule {
    pub label: &'static str,
    pub is_met: bool,
}

pub fn is_email(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_no_local = local.is_empty();
    let has_second_at = domain.contains('@');
    if has_no_local || has_second_at {
        return false;
    }
    let parts: Vec<&str> = domain.split('.').collect();
    let has_two_parts = parts.len() > 1;
    let has_empty_part = parts.iter().any(|part| part.is_empty());
    has_two_parts && !has_empty_part
}

pub fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your email".to_string());
    }
    let is_valid = is_email(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

pub fn required_problem_of(text: &str, message: &str) -> Option<String> {
    let is_empty = text.trim().is_empty();
    if is_empty {
        return Some(message.to_string());
    }
    None
}

pub fn rules_of(password: &str) -> [PasswordRule; RULE_COUNT] {
    let length = password.chars().count();
    let has_digit = password.chars().any(|character| character.is_ascii_digit());
    let has_uppercase = password.chars().any(char::is_uppercase);
    let has_lowercase = password.chars().any(char::is_lowercase);
    [
        PasswordRule {
            label: "At least 10 characters",
            is_met: length >= PASSWORD_MIN_LENGTH,
        },
        PasswordRule {
            label: "One number",
            is_met: has_digit,
        },
        PasswordRule {
            label: "Upper and lower case letters",
            is_met: has_uppercase && has_lowercase,
        },
    ]
}

pub fn password_problem_of(password: &str) -> Option<String> {
    let rules = rules_of(password);
    let are_met = rules.iter().all(|rule| rule.is_met);
    if are_met {
        return None;
    }
    Some("Meet every rule below to continue".to_string())
}

pub fn slug_of(name: &str) -> String {
    let lowered = name.to_lowercase();
    let words = lowered.split(|character: char| !character.is_ascii_alphanumeric());
    let kept: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    kept.join("-")
}
