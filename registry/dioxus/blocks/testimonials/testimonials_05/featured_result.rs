use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::wash::Wash;

use super::data::{CUSTOMERS, Customer, Trend};

fn result_labels() -> Vec<String> {
    CUSTOMERS
        .iter()
        .map(|customer| customer.result.label.to_string())
        .collect::<Vec<String>>()
}

const PERCENT_SUFFIX: &str = "%";

const WORD_MS: i32 = 38;

const FADE_IN: &str = "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

fn arrival_of(is_streamed: bool) -> Option<&'static str> {
    if is_streamed {
        return Some(FADE_IN);
    }
    None
}

fn whole_quote_fade_of(is_streamed: bool, should_reduce_motion: bool) -> Option<&'static str> {
    if !should_reduce_motion {
        return None;
    }
    arrival_of(is_streamed)
}

impl PartialEq for Customer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn trend_text(trend: Trend) -> &'static str {
    match trend {
        Trend::Down => "down",
        Trend::Up => "up",
    }
}

#[component]
pub fn FeaturedResult(customer: &'static Customer, position: i32, is_streamed: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_up = customer.result.trend == Trend::Up;
    let is_word_by_word = is_streamed && !should_reduce_motion();
    let class = whole_quote_fade_of(is_streamed, should_reduce_motion());
    let number_value = u32::try_from(WORD_MS).unwrap_or_default();
    let class_2 = cn(&[
        "flex items-center gap-3",
        arrival_of(is_streamed).unwrap_or_default(),
    ]);
    let number_value_2 = f64::from(customer.result.percent);
    let swap_key = trend_text(customer.result.trend);
    let labels = result_labels();
    let position_value = f64::from(position);
    rsx! {
        div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] relative isolate grid grid-cols-1 gap-8 rounded-2xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-8 @3xl:grid-cols-[minmax(0,1fr)_17rem] @3xl:gap-12",
            Wash {
            }
            figure { class: "flex flex-col justify-between gap-8",
                blockquote { class: "grid text-lg leading-8 font-medium text-pretty *:col-start-1 *:row-start-1 @3xl:text-xl @3xl:leading-8",
                    for candidate in CUSTOMERS.iter() {
                        p {
                            key: "{candidate.id}",
                            aria_hidden: "true",
                            class: "invisible",
                            "{candidate.long}"
                        }
                    }
                    p { key: "{customer.id}", class,
                        StreamedInk {
                            text: "{customer.long}",
                            is_streaming: is_word_by_word,
                            word_ms: number_value,
                        }
                    }
                }
                figcaption { key: "{customer.id}", class: class_2,
                    Avatar { seed: "{customer.person.name}", class: "size-10" }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-sm font-medium", "{customer.person.name}" }
                        span { class: "text-muted-foreground truncate text-[13px]",
                            "{customer.person.role}"
                            ", "
                            "{customer.company}"
                        }
                    }
                    CompanyMark { seed: "{customer.company}", size: CompanyMarkSize::Lg }
                }
            }
            div { class: "bg-foreground/[0.04] flex flex-col justify-between gap-6 rounded-xl p-5",
                span { class: "text-muted-foreground text-xs", "The number that moved" }
                div { class: "flex flex-col gap-2",
                    MotionNumber {
                        value: number_value_2,
                        suffix: PERCENT_SUFFIX,
                        class: "text-5xl font-semibold",
                    }
                    span { class: "text-muted-foreground flex items-center gap-1.5 text-sm",
                        Swap {
                            swap_key: "{swap_key}",
                            class: "text-success-foreground",
                            if is_up {
                                TrendingUpIcon { class: "size-4" }
                            }
                            if !is_up {
                                TrendingDownIcon { class: "size-4" }
                            }
                        }
                        WordRoll {
                            text: "{customer.result.label}",
                            labels,
                            value: position_value,
                        }
                    }
                }
            }
        }
    }
}
