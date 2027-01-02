use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, CircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Swap;

const MIN_LENGTH: usize = 10;

const LONG_LENGTH: usize = 14;

const PERSONAL_MIN_LENGTH: usize = 3;

pub const RULE_COUNT: usize = 4;

pub const TOP_LEVEL: usize = 4;

fn rule_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn rule_met_look() -> Look {
    Look::new().text_color(theme().foreground)
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .h_1()
        .flex_1()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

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

fn level_fill_of(level: usize) -> Look {
    match level {
        1 => Look::new().bg(theme().destructive),
        2 => Look::new().bg(theme().warning),
        3 => Look::new().bg(theme().info),
        _ => Look::new().bg(theme().success),
    }
}

fn bar_look_of(index: usize, level: usize) -> Look {
    let is_lit = index < level;
    if !is_lit {
        return bar_look();
    }
    cn([bar_look(), level_fill_of(level)])
}

fn rule_look_of(is_met: bool) -> Look {
    if !is_met {
        return rule_look();
    }
    cn([rule_look(), rule_met_look()])
}

fn summary_of(rules: &[PasswordRule]) -> String {
    let count = met_count_of(rules);
    format!("{count} of {RULE_COUNT} password rules met")
}

fn rule_glyph_of(is_met: bool) -> AnyElement {
    if is_met {
        return div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.15))
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_4()
                    .items_center()
                    .justify_center()
                    .rounded_full(),
            )
            .child(
                CheckIcon::new()
                    .look(Look::new().size_2p5())
                    .stroke_width(2.5),
            )
            .into_any_element();
    }
    CircleIcon::new()
        .look(
            Look::new()
                .text_color(theme().muted_foreground.opacity(0.6))
                .size_4(),
        )
        .into_any_element()
}

pub struct RuleList {
    key: Key,
    rules: [PasswordRule; RULE_COUNT],
    look: Option<Look>,
}

component!(RuleList);

#[allow(dead_code)]
impl RuleList {
    #[track_caller]
    pub fn new(rules: [PasswordRule; RULE_COUNT]) -> Self {
        Self {
            key: Key::here(),
            rules,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RuleList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { rules, look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let summary = summary_of(&rules);
        div()
            .look(caller_looks)
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_x_4()
                            .gap_y_1p5()
                            .sm(|look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .children(rules.into_iter().map(|rule| {
                        div()
                            .id(rule.label)
                            .look(rule_look_of(rule.is_met))
                            .child(
                                Swap::new()
                                    .swap_key(rule.is_met.to_string())
                                    .content({ move || rule_glyph_of(rule.is_met) }),
                            )
                            .child(rule.label)
                    })),
            )
            .child(div().look(Look::new().sr_only()).child(summary))
    }
}

pub struct StrengthMeter {
    key: Key,
    level: usize,
}

component!(StrengthMeter);
ndekoui_gpui::default_new!(StrengthMeter);

#[allow(dead_code)]
impl StrengthMeter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            level: 0,
        }
    }

    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }
}

impl RenderOnce for StrengthMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { level, .. } = self;

        let word = level_word_of(level);
        div()
            .look(Look::new().flex().items_center().gap_3().pt_2p5())
            .child(
                div()
                    .look(Look::new().flex().flex_1().gap_1())
                    .data("aria-hidden", true)
                    .children(
                        (0..TOP_LEVEL).map(|index| div().id(index).look(bar_look_of(index, level))),
                    ),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_20()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Password strength: "),
                    )
                    .child(word),
            )
    }
}
