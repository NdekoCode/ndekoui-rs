use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowDownIcon, ArrowUpIcon, RouteIcon};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::switch::Switch;
use crate::components::textarea::Textarea;

use self::parts::panel::{HINT, PanelCard, WELL};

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

fn row_class_of(is_winner: bool, is_on: bool) -> String {
    let base = "grid grid-cols-[1.25rem_minmax(0,1fr)_auto] items-center gap-x-2.5 gap-y-2 p-3 transition-[background-color,opacity] duration-200";
    if is_winner {
        return cn(&[WELL, base, "bg-success/10"]);
    }
    if !is_on {
        return cn(&[WELL, base, "opacity-60"]);
    }
    cn(&[WELL, base])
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

#[component]
pub fn AiStudio16() -> Element {
    let mut rules = use_signal(|| START_RULES.to_vec());
    let mut request = use_signal(|| SAMPLES[1].1.to_string());
    let current = rules();
    let winner = winner_of(&current, &request.read());
    let last = current.len() - 1;

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Model router",
            hint: "Rules are read from the top. The first that applies takes the request.",
            note: "Fictional models. The tests are simple checks on the text.",
            div { class: "flex flex-col gap-2",
                div { class: "flex flex-wrap gap-1.5",
                    for (label, sample) in SAMPLES {
                        Button {
                            key: "{label}",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| request.set(sample.to_string()),
                            "{label}"
                        }
                    }
                }
                Textarea {
                    value: request(),
                    aria_label: "Request to route",
                    placeholder: "Write a request",
                    on_value_change: move |next: String| request.set(next),
                }
            }
            ol { class: "flex flex-col gap-1.5",
                for (position, rule) in current.iter().copied().enumerate() {
                    li { key: "{key_of(rule.test)}", class: row_class_of(winner == Some(position), rule.is_on),
                        span { class: "text-muted-foreground text-xs tabular-nums", "{position + 1}" }
                        div { class: "flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1",
                            span { class: "text-[13px] font-medium", {label_of(rule.test)} }
                            Badge {
                                variant: verdict_variant_of(verdict_of(position, winner, &rule, &request.read())),
                                {verdict_of(position, winner, &rule, &request.read())}
                            }
                        }
                        Switch {
                            checked: rule.is_on,
                            aria_label: "Use the rule {label_of(rule.test)}",
                            on_checked_change: move |next: bool| rules.write()[position].is_on = next,
                        }
                        div { class: "col-span-2 col-start-2 flex items-center gap-1",
                            RouteIcon { class: "text-muted-foreground size-3.5" }
                            Select {
                                value: Some(rule.model.to_string()),
                                on_value_change: move |next: Option<String>| {
                                    let name = next.unwrap_or_default();
                                    rules.write()[position].model = known_model_of(&name);
                                },
                                SelectTrigger { aria_label: "Model for this rule", class: "bg-card me-auto w-40", SelectValue {} }
                                SelectContent {
                                    for model in MODELS {
                                        SelectItem { key: "{model}", value: model, "{model}" }
                                    }
                                }
                            }
                            Button {
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Ghost,
                                disabled: position == 0,
                                focusable_when_disabled: true,
                                aria_label: "Read this rule earlier",
                                onclick: move |_| {
                                    let next = moved(&rules.peek(), position, true);
                                    rules.set(next);
                                },
                                ArrowUpIcon {}
                            }
                            Button {
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Ghost,
                                disabled: position == last,
                                focusable_when_disabled: true,
                                aria_label: "Read this rule later",
                                onclick: move |_| {
                                    let next = moved(&rules.peek(), position, false);
                                    rules.set(next);
                                },
                                ArrowDownIcon {}
                            }
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: "text-[13px] font-medium", {route_of(&current, &request.read())} }
            p { class: HINT, "Everything else goes to {FALLBACK}." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
