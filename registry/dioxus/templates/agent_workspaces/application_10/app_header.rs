use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{MODEL, WORKSPACE};
use super::session::Stage;

/// Every status word, in the order of the stages.
const STATUS_WORDS: [&str; 8] = [
    "Ready",
    "Researching",
    "Answering",
    "Answered",
    "Waiting on you",
    "Sharing",
    "Done",
    "Done",
];

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ready",
        Stage::Researching => "Researching",
        Stage::Answering => "Answering",
        Stage::Answered => "Answered",
        Stage::Asking => "Waiting on you",
        Stage::Sharing => "Sharing",
        Stage::Shared | Stage::Kept => "Done",
    }
}

fn status_dot_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "bg-muted-foreground/45",
        Stage::Asking => "bg-warning",
        Stage::Shared | Stage::Kept => "bg-success",
        Stage::Researching | Stage::Answering | Stage::Answered | Stage::Sharing => "bg-info",
    }
}

fn pulse_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Researching | Stage::Answering | Stage::Sharing => "animate-pulse",
        _ => "",
    }
}

/// The workspace, the run's status, the model and its cost, and the button
/// that opens the memo when it lives in a sheet.
#[component]
pub fn AppHeader(
    stage: Stage,
    cost_usd: f64,
    is_memo_being_written: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_memo: EventHandler<()>,
) -> Element {
    let dot_class = cn(&[DOT, status_dot_of(stage), pulse_of(stage)]);

    rsx! {
        header { class: "flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5",
            div { class: "flex min-w-40 flex-1 items-center gap-2.5",
                CompanyMark { seed: WORKSPACE.name, size: CompanyMarkSize::Lg }
                div { class: "flex min-w-0 flex-col leading-tight",
                    h1 { class: "truncate text-sm font-medium",
                        "{WORKSPACE.name}"
                        span { class: "text-muted-foreground font-normal", " / {WORKSPACE.space}" }
                    }
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { "aria-hidden": "true", class: dot_class }
                        WordRoll {
                            text: status_word_of(stage),
                            labels: status_words(),
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
                span { class: "flex items-center gap-1.5 text-xs",
                    BrandTile { brand: MODEL.brand }
                    span { class: "sr-only @sm:not-sr-only", "{MODEL.name}" }
                }
                span { class: "flex items-center gap-1.5 text-xs",
                    span { class: "sr-only", "Cost of this run" }
                    MotionNumber {
                        value: cost_usd,
                        format: COST_FORMAT,
                        class: "font-medium",
                    }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "data-memo-open": "true",
                    aria_haspopup: "dialog",
                    onclick: move |_| on_open_memo.call(()),
                    class: "@3xl:hidden",
                    if is_memo_being_written {
                        span {
                            "aria-hidden": "true",
                            class: "bg-info size-1.5 rounded-full",
                        }
                    }
                    "Memo"
                }
            }
        }
    }
}
