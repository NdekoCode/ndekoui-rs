use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MenuIcon;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::step_seed_of;
use super::session::{StepStatus, Turn, TurnStage};

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

/// The words the status can take besides a running step's title.
const FIXED_WORDS: [&str; 7] = [
    "Ready",
    "Working",
    "Thinking",
    "Waiting on you",
    "Answering",
    "Done",
    "Done",
];

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn running_title_of(turn: &Turn) -> &'static str {
    let mut steps = turn.steps.iter();
    let running = steps.find(|run| run.status == StepStatus::Running);
    let Some(running) = running else {
        return "Working";
    };
    let seed = step_seed_of(running.id);
    seed.title
}

/// What the agent does now: a running step's title while it works.
pub fn status_word_of(turn: Option<&Turn>) -> &'static str {
    let Some(turn) = turn else {
        return "Ready";
    };
    match turn.stage {
        TurnStage::Working => running_title_of(turn),
        TurnStage::Thinking => "Thinking",
        TurnStage::Asking => "Waiting on you",
        TurnStage::Answering => "Answering",
        TurnStage::Done | TurnStage::Declined => "Done",
    }
}

fn words_with(status_word: &str) -> Vec<String> {
    let fixed = FIXED_WORDS.map(String::from);
    let mut words = Vec::from(fixed);
    words.push(status_word.to_string());
    words
}

fn dot_tone_of(stage: Option<TurnStage>) -> &'static str {
    match stage {
        None => "bg-muted-foreground/45",
        Some(TurnStage::Asking) => "bg-warning",
        Some(TurnStage::Done | TurnStage::Declined) => "bg-success",
        Some(_) => "bg-info",
    }
}

fn pulse_of(stage: Option<TurnStage>) -> &'static str {
    match stage {
        Some(TurnStage::Thinking | TurnStage::Working | TurnStage::Answering) => "animate-pulse",
        _ => "",
    }
}

/// The session's title and status, its cost, and the button that opens
/// the sessions when they live in a sheet.
#[component]
pub fn SessionHeader(
    title: &'static str,
    #[props(!optional)] stage: Option<TurnStage>,
    status_word: &'static str,
    cost_usd: f64,
    has_sheet: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_sessions: EventHandler<()>,
) -> Element {
    let dot_class = cn(&[DOT, dot_tone_of(stage), pulse_of(stage)]);

    rsx! {
        header { class: "flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-3 py-2.5 @xl:px-4",
            div { class: "flex min-w-40 flex-1 items-center gap-2",
                if has_sheet {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        "data-sidebar-open": "true",
                        aria_label: "Open the sessions",
                        aria_haspopup: "dialog",
                        onclick: move |_| on_open_sessions.call(()),
                        class: "text-muted-foreground",
                        MenuIcon {}
                    }
                }
                div { class: "flex min-w-0 flex-col leading-tight",
                    h1 { class: "truncate text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { "aria-hidden": "true", class: dot_class }
                        WordRoll {
                            text: status_word,
                            labels: words_with(status_word),
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
                span { class: "flex items-center gap-1.5 text-xs",
                    span { class: "sr-only", "Cost of this session" }
                    MotionNumber {
                        value: cost_usd,
                        format: COST_FORMAT,
                        class: "font-medium",
                    }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
            }
        }
    }
}
