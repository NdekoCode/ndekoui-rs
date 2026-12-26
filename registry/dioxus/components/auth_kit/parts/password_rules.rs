#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CircleIcon};

use crate::components::ui::chat_motion::Swap;

const MIN_LENGTH: usize = 10;

const LONG_LENGTH: usize = 14;

const PERSONAL_MIN_LENGTH: usize = 3;

pub const RULE_COUNT: usize = 4;

pub const TOP_LEVEL: usize = 4;

const RULE: &str =
    "text-muted-foreground flex items-center gap-2 text-xs transition-colors duration-150";

const RULE_MET: &str = "text-foreground";

const BAR: &str = "bg-foreground/10 h-1 flex-1 rounded-full transition-colors duration-200 motion-reduce:transition-none";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PasswordRule {
    pub label: &'static str,
    pub is_met: bool,
}

pub fn rules_of(password: &str, email: &str) -> [PasswordRule; RULE_COUNT] {
    let length = password.chars().count();
    let has_password = length > 0;
    let has_digit = password.chars().any(|character| character.is_ascii_digit());
    let has_uppercase = password.chars().any(char::is_uppercase);
    let has_lowercase = password.chars().any(char::is_lowercase);
    let is_personal = names_owner(password, email);
    [
        PasswordRule {
            label: "At least 10 characters",
            is_met: length >= MIN_LENGTH,
        },
        PasswordRule {
            label: "One number",
            is_met: has_digit,
        },
        PasswordRule {
            label: "Upper and lower case",
            is_met: has_uppercase && has_lowercase,
        },
        PasswordRule {
            label: "Not your email",
            is_met: has_password && !is_personal,
        },
    ]
}

fn names_owner(password: &str, email: &str) -> bool {
    let lowered = email.trim().to_lowercase();
    let local = lowered.split('@').next().unwrap_or_default();
    let is_telling = local.chars().count() >= PERSONAL_MIN_LENGTH;
    is_telling && password.to_lowercase().contains(local)
}

pub fn are_met(rules: &[PasswordRule]) -> bool {
    rules.iter().all(|rule| rule.is_met)
}

fn met_count_of(rules: &[PasswordRule]) -> usize {
    rules.iter().filter(|rule| rule.is_met).count()
}

pub fn level_of(password: &str, rules: &[PasswordRule]) -> usize {
    if password.is_empty() {
        return 0;
    }
    let is_long = password.chars().count() >= LONG_LENGTH;
    let is_strong = are_met(rules) && is_long;
    if is_strong {
        return TOP_LEVEL;
    }
    met_count_of(rules).clamp(1, TOP_LEVEL - 1)
}

fn level_word_of(level: usize) -> &'static str {
    match level {
        0 => "Not typed yet",
        1 => "Weak",
        2 => "Fair",
        3 => "Good",
        _ => "Strong",
    }
}

fn level_fill_of(level: usize) -> &'static str {
    match level {
        1 => "bg-destructive",
        2 => "bg-warning",
        3 => "bg-info",
        _ => "bg-success",
    }
}

fn bar_class_of(index: usize, level: usize) -> String {
    let is_lit = index < level;
    if !is_lit {
        return BAR.to_string();
    }
    cn(&[BAR, level_fill_of(level)])
}

fn rule_class_of(is_met: bool) -> String {
    if !is_met {
        return RULE.to_string();
    }
    cn(&[RULE, RULE_MET])
}

fn summary_of(rules: &[PasswordRule]) -> String {
    let count = met_count_of(rules);
    format!("{count} of {RULE_COUNT} password rules met")
}

fn rule_glyph_of(is_met: bool) -> Element {
    if is_met {
        return rsx! {
            span { class: "bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full",
                CheckIcon { stroke_width: 2.5, class: "size-2.5" }
            }
        };
    }
    rsx! {
        CircleIcon { class: "text-muted-foreground/60 size-4" }
    }
}

#[component]
pub fn RuleList(
    rules: [PasswordRule; RULE_COUNT],
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let summary = summary_of(&rules);
    rsx! {
        div { class: caller_classes,
            ul { class: "grid gap-x-4 gap-y-1.5 sm:grid-cols-2",
                for rule in rules {
                    li { key: "{rule.label}", class: rule_class_of(rule.is_met),
                        Swap { swap_key: rule.is_met.to_string(), {rule_glyph_of(rule.is_met)} }
                        "{rule.label}"
                    }
                }
            }
            span { aria_live: "polite", class: "sr-only", "{summary}" }
        }
    }
}

#[component]
pub fn StrengthMeter(level: usize) -> Element {
    let word = level_word_of(level);
    rsx! {
        div { class: "flex items-center gap-3 pt-2.5",
            div { "aria-hidden": "true", class: "flex flex-1 gap-1",
                for index in 0..TOP_LEVEL {
                    span { key: "{index}", class: bar_class_of(index, level) }
                }
            }
            span { class: "text-muted-foreground w-20 text-end text-xs",
                span { class: "sr-only", "Password strength: " }
                "{word}"
            }
        }
    }
}
