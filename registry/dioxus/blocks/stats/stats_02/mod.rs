pub mod data;
pub mod score_card;
pub mod score_ring;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::TrendingUpIcon;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{RESULTS, Result, ResultId, SECTION};
use self::score_card::ScoreCard;

const ARRIVES_AFTER_MS: i32 = 500;

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

impl PartialEq for Result {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn result_id_text(result_id: ResultId) -> &'static str {
    match result_id {
        ResultId::Handoff => "handoff",
        ResultId::Reply => "reply",
        ResultId::Hours => "hours",
    }
}

#[component]
fn ResultItem(result: &'static Result, is_rolled: bool) -> Element {
    let number_value = shown_of(is_rolled, result.value);
    let format = NumberFormatOptions {
        minimum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
        maximum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
        ..NumberFormatOptions::new()
    };
    rsx! {
        li { class: "bg-foreground/[0.05] flex min-w-0 flex-col gap-3 rounded-xl p-5",
            p { class: "flex",
                MotionNumber {
                    value: number_value,
                    format,
                    suffix: "{result.suffix}",
                    class: "text-4xl font-semibold @2xl:text-5xl",
                }
            }
            div { class: "flex flex-col gap-1",
                p { class: "text-[13px] font-medium", "{result.label}" }
                p { class: "text-muted-foreground text-xs text-pretty", "{result.compare}" }
            }
        }
    }
}

/// A dark section with a mission line, three results that count up once with
/// what each is compared to, and a card set at an angle whose ring closes as
/// its score rolls.
#[component]
pub fn Stats02() -> Element {
    let mut has_arrived = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let autoplay = use_autoplay(
        vec![AutoplayStep::new(f64::from(ARRIVES_AFTER_MS), move || {
            has_arrived.set(true)
        })],
        AutoplayOptions::new().on_reset(move || has_arrived.set(false)),
    );
    let is_autoplaying = use_memo(move || autoplay.is_autoplaying());
    let restart = move || autoplay.restart();
    let is_taken_over = !is_autoplaying();
    let is_rolled = has_arrived() || is_taken_over;
    let can_replay = is_rolled && !should_reduce_motion();
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "dark bg-sidebar text-foreground @container w-full",
            div { class: "mx-auto flex max-w-6xl flex-col gap-12 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                    p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                        TrendingUpIcon { class: "size-4" }
                        "{SECTION.label}"
                    }
                    div { class: "flex items-center gap-2",
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| restart(),
                            label: "Replay",
                        }
                        Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                    }
                }
                div { class: "grid items-center gap-12 @4xl:grid-cols-[minmax(0,1fr)_18rem]",
                    div { class: "flex flex-col gap-10",
                        h2 { class: "max-w-3xl text-3xl font-semibold text-balance @2xl:text-5xl",
                            "{SECTION.mission}"
                        }
                        ul { class: "grid gap-3 @2xl:grid-cols-3",
                            for result in RESULTS.iter() {
                                ResultItem {
                                    key: "{result_id_text(result.id)}",
                                    result,
                                    is_rolled,
                                }
                            }
                        }
                        p { class: "text-muted-foreground text-xs", "{SECTION.note}" }
                    }
                    ScoreCard { is_rolled }
                }
            }
        }
    }
}
