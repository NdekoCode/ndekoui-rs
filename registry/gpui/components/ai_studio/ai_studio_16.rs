use gpui::Role;
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon, RouteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, hint_look, well_look};

const LONG_FROM: usize = 160;

const FALLBACK: &str = "Alder Small";

const MODELS: [&str; 4] = ["Alder Large", "Alder Small", "Birch Mini", "Cedar Pro"];

const SAMPLES: [(&str, &str); 4] = [
    ("Short question", "When do you open on Sunday?"),
    (
        "Code",
        "Why does this fail? fn main() { let total = sum(items); }",
    ),
    (
        "Personal data",
        "Please update my address, my card ends in 4242 and my email is mara@halden.example",
    ),
    (
        "Long text",
        "Here are the minutes of the meeting. We looked at the budget of the spring season, then at the two rooms that need new lights, and we agreed that the garden stays open during the works. Please turn this into five points for the team.",
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Test {
    Private,
    Code,
    Long,
    Brief,
}

#[derive(Clone, Copy, PartialEq)]
struct Rule {
    test: Test,
    model: &'static str,
    is_on: bool,
}

const START_RULES: [Rule; 4] = [
    Rule {
        test: Test::Private,
        model: "Cedar Pro",
        is_on: true,
    },
    Rule {
        test: Test::Code,
        model: "Alder Large",
        is_on: true,
    },
    Rule {
        test: Test::Long,
        model: "Alder Large",
        is_on: true,
    },
    Rule {
        test: Test::Brief,
        model: "Birch Mini",
        is_on: true,
    },
];

fn label_of(test: Test) -> &'static str {
    match test {
        Test::Private => "Holds personal data",
        Test::Code => "Holds code",
        Test::Long => "Is longer than 160 letters",
        Test::Brief => "Is shorter than 40 letters",
    }
}

fn key_of(test: Test) -> &'static str {
    match test {
        Test::Private => "private",
        Test::Code => "code",
        Test::Long => "long",
        Test::Brief => "brief",
    }
}

fn matches(test: Test, request: &str) -> bool {
    let length = request.chars().count();
    match test {
        Test::Private => {
            let has_email = request.contains('@');
            let has_card = request.to_lowercase().contains("card");
            has_email || has_card
        }
        Test::Code => {
            let has_braces = request.contains('{');
            let has_call = request.contains("()");
            has_braces || has_call
        }
        Test::Long => length > LONG_FROM,
        Test::Brief => length < 40,
    }
}

fn winner_of(rules: &[Rule], request: &str) -> Option<usize> {
    if request.trim().is_empty() {
        return None;
    }
    rules
        .iter()
        .position(|rule| rule.is_on && matches(rule.test, request))
}

fn route_of(rules: &[Rule], request: &str) -> String {
    if request.trim().is_empty() {
        return "Write a request to see where it goes.".to_string();
    }
    match winner_of(rules, request) {
        Some(index) => {
            let number = index + 1;
            format!("Rule {number} sends it to {}", rules[index].model)
        }
        None => format!("No rule applies, it goes to {FALLBACK}"),
    }
}

fn verdict_of(position: usize, winner: Option<usize>, rule: &Rule, request: &str) -> &'static str {
    if !rule.is_on {
        return "Off";
    }
    if winner == Some(position) {
        return "Takes it";
    }
    let is_after = winner.is_some_and(|winner| position > winner);
    if is_after {
        return "Not reached";
    }
    if request.trim().is_empty() {
        return "Waiting";
    }
    "Does not apply"
}

fn verdict_variant_of(verdict: &str) -> BadgeVariant {
    if verdict == "Takes it" {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn row_look_of(is_winner: bool, is_on: bool) -> Look {
    let base = Look::new()
        .grid()
        .grid_columns(&[Track::Rem(1.25), Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_2p5()
        .gap_y_2()
        .p_3()
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default);
    if is_winner {
        return cn([
            well_look(),
            base,
            Look::new().bg(theme().success.opacity(0.1)),
        ]);
    }
    if !is_on {
        return cn([well_look(), base, Look::new().opacity(0.6)]);
    }
    cn([well_look(), base])
}

fn moved(rules: &[Rule], position: usize, is_up: bool) -> Vec<Rule> {
    let mut next = rules.to_vec();
    let last = next.len() - 1;
    let target = match is_up {
        true => position.saturating_sub(1),
        false => (position + 1).min(last),
    };
    next.swap(position, target);
    next
}

fn known_model_of(name: &str) -> &'static str {
    let found = MODELS.iter().find(|model| **model == name);
    found.copied().unwrap_or(FALLBACK)
}

pub struct AiStudio16 {
    key: Key,
}

component!(AiStudio16);
ndekoui_gpui::default_new!(AiStudio16);

#[allow(dead_code)]
impl AiStudio16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rules = use_signal(window, cx, || START_RULES.to_vec());
        let request = use_signal(window, cx, || SAMPLES[1].1.to_string());
        let current = rules();
        let winner = winner_of(&current, &request.read());
        let last = current.len() - 1;

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Model router")
            .hint("Rules are read from the top. The first that applies takes the request.")
            .note("Fictional models. The tests are simple checks on the text.")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1p5())
                            .children(SAMPLES.into_iter().map(|(label, sample)| {
                                Button::new()
                                    .key(label)
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .on_click({
                                        let request = request.clone();
                                        move |_| request.set(sample.to_string())
                                    })
                                    .child(label)
                            })),
                    )
                    .child(
                        Textarea::new()
                            .value(request())
                            .aria_label("Request to route")
                            .placeholder("Write a request")
                            .on_value_change({
                                let request = request.clone();
                                move |next: String| request.set(next)
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(current.iter().copied().enumerate().map(|(position, rule)| {
                        div()
                            .id(key_of(rule.test))
                            .look(row_look_of(winner == Some(position), rule.is_on))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child((position + 1).to_string()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(label_of(rule.test)),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(verdict_variant_of(verdict_of(
                                                position,
                                                winner,
                                                &rule,
                                                &request.read(),
                                            )))
                                            .child(verdict_of(
                                                position,
                                                winner,
                                                &rule,
                                                &request.read(),
                                            )),
                                    ),
                            )
                            .child(
                                Switch::new()
                                    .checked(rule.is_on)
                                    .aria_label(format!("Use the rule {}", label_of(rule.test)))
                                    .on_checked_change({
                                        let position = position.clone();
                                        let rules = rules.clone();
                                        move |next: bool| rules.write()[position].is_on = next
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .col_span(2)
                                            .col_start(2)
                                            .flex()
                                            .items_center()
                                            .gap_1(),
                                    )
                                    .child(RouteIcon::new().look(
                                        Look::new().text_color(theme().muted_foreground).size_3p5(),
                                    ))
                                    .child(
                                        Select::new()
                                            .value(Some(rule.model.to_string()))
                                            .on_value_change({
                                                let position = position.clone();
                                                let rules = rules.clone();
                                                move |next: Option<String>| {
                                                    let name = next.unwrap_or_default();
                                                    rules.write()[position].model =
                                                        known_model_of(&name);
                                                }
                                            })
                                            .child(
                                                SelectTrigger::new()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().card)
                                                            .mr_auto()
                                                            .w_40(),
                                                    )
                                                    .aria_label("Model for this rule")
                                                    .child(SelectValue::new()),
                                            )
                                            .child(SelectContent::new().children(
                                                MODELS.into_iter().map(|model| {
                                                    SelectItem::new()
                                                        .key(model)
                                                        .value(model)
                                                        .child(model)
                                                }),
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::IconSm)
                                            .variant(ButtonVariant::Ghost)
                                            .disabled(position == 0)
                                            .focusable_when_disabled(true)
                                            .aria_label("Read this rule earlier")
                                            .on_click({
                                                let position = position.clone();
                                                let rules = rules.clone();
                                                move |_| {
                                                    let next = moved(&rules.peek(), position, true);
                                                    rules.set(next);
                                                }
                                            })
                                            .child(ArrowUpIcon::new()),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::IconSm)
                                            .variant(ButtonVariant::Ghost)
                                            .disabled(position == last)
                                            .focusable_when_disabled(true)
                                            .aria_label("Read this rule later")
                                            .on_click({
                                                let rules = rules.clone();
                                                move |_| {
                                                    let next =
                                                        moved(&rules.peek(), position, false);
                                                    rules.set(next);
                                                }
                                            })
                                            .child(ArrowDownIcon::new()),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(route_of(&current, &request.read())),
            )
            .child(
                div()
                    .look(hint_look())
                    .child(format!("Everything else goes to {FALLBACK}.")),
            )
    }
}
