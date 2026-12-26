#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon};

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

fn rule_glyph_of(is_met: bool) -> AnyView {
    if is_met {
        return view! {
            <span class="bg-success/15 text-success-foreground flex size-4 items-center justify-center rounded-full">
                <CheckIcon stroke_width=2.5 class="size-2.5" />
            </span>
        }
        .into_any();
    }
    view! { <CircleIcon class="text-muted-foreground/60 size-4" /> }.into_any()
}

#[component]
fn RuleRow(index: usize, rules: Signal<[PasswordRule; RULE_COUNT]>) -> impl IntoView {
    let label = rules.with_untracked(|rules| rules[index].label);
    let is_met = Memo::new(move |_| rules.with(|rules| rules[index].is_met));
    let glyph_key = Signal::derive(move || is_met.get().to_string());
    view! {
        <li class=move || rule_class_of(is_met.get())>
            <Swap swap_key=glyph_key>{move || rule_glyph_of(is_met.get())}</Swap>
            {label}
        </li>
    }
}

#[component]
pub fn RuleList(
    #[prop(into)] rules: Signal<[PasswordRule; RULE_COUNT]>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let summary = move || rules.with(|rules| summary_of(rules));
    let rows = (0..RULE_COUNT).map(|index| view! { <RuleRow index=index rules=rules /> });
    view! {
        <div class=move || class.get().unwrap_or_default()>
            <ul class="grid gap-x-4 gap-y-1.5 sm:grid-cols-2">{rows.collect_view()}</ul>
            <span aria-live="polite" class="sr-only">
                {summary}
            </span>
        </div>
    }
}

#[component]
pub fn StrengthMeter(#[prop(into)] level: Signal<usize>) -> impl IntoView {
    let bars = (0..TOP_LEVEL).map(|index| {
        view! { <span class=move || bar_class_of(index, level.get())></span> }
    });
    view! {
        <div class="flex items-center gap-3 pt-2.5">
            <div aria-hidden="true" class="flex flex-1 gap-1">
                {bars.collect_view()}
            </div>
            <span class="text-muted-foreground w-20 text-end text-xs">
                <span class="sr-only">"Password strength: "</span>
                {move || level_word_of(level.get())}
            </span>
        </div>
    }
}
