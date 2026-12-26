use dioxus::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::rating::{Rating, RatingSize, rating_text_of};
use crate::components::ui::textarea::Textarea;

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-md rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PARTS: [&str; 4] = ["Comfort", "Cleanliness", "Welcome", "Location"];

fn average_of(scores: &[f64]) -> f64 {
    let given: Vec<f64> = scores
        .iter()
        .copied()
        .filter(|score| *score > 0.0)
        .collect();
    if given.is_empty() {
        return 0.0;
    }
    let total: f64 = given.iter().sum();
    total / given.len() as f64
}

fn left_text_of(scores: &[f64]) -> String {
    let left = scores.iter().filter(|score| **score == 0.0).count();
    match left {
        0 => "Ready to send.".to_string(),
        1 => "1 part left to rate.".to_string(),
        _ => format!("{left} parts left to rate."),
    }
}

fn is_complete(scores: &[f64]) -> bool {
    scores.iter().all(|score| *score > 0.0)
}

fn average_text_of(average: f64) -> String {
    if average == 0.0 {
        return "No score yet".to_string();
    }
    format!("{average:.1} on average")
}

#[component]
pub fn Rating01() -> Element {
    let mut scores = use_signal(|| vec![0.0; PARTS.len()]);
    let mut comment = use_signal(String::new);
    let mut is_sent = use_signal(|| false);
    let average = average_of(&scores.read());
    let can_send = is_complete(&scores.read());
    let left_text = left_text_of(&scores.read());
    let sent_comment = comment.read().trim().to_string();
    rsx! {
        section { aria_label: "Your stay", class: CARD,
            AnimatedSize {
                div { class: "flex items-center gap-3 pb-4",
                    MeshTile { seed: "Copper Attic", class: "size-12 shrink-0 rounded-lg" }
                    div { class: "min-w-0 flex-1",
                        h3 { class: "truncate text-sm font-medium", "Copper Attic, two nights" }
                        p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{average_text_of(average)}" }
                    }
                }
                if is_sent() {
                    div { class: "flex flex-col items-center gap-3 py-2 text-center",
                        DrawnCheck { tone: DrawnCheckTone::Success, class: "size-9" }
                        p { class: "text-sm font-medium", "Your review is with the host" }
                        Rating { label: "Your average", value: average, read_only: true }
                        if !sent_comment.is_empty() {
                            p { class: "text-muted-foreground text-[13px] text-pretty", "{sent_comment}" }
                        }
                        Button { variant: ButtonVariant::Outline, onclick: move |_| is_sent.set(false),
                            "Change my review"
                        }
                    }
                } else {
                    div { class: "flex flex-col gap-4",
                        ul { class: "flex flex-col gap-1",
                            for (index , part) in PARTS.into_iter().enumerate() {
                                li { key: "{part}", class: "flex h-9 items-center justify-between gap-3",
                                    span { class: "text-[13px]", "{part}" }
                                    div { class: "flex items-center gap-2",
                                        span { class: "text-muted-foreground text-xs tabular-nums",
                                            "{rating_text_of(scores.read()[index], 5)}"
                                        }
                                        Rating {
                                            label: part,
                                            size: RatingSize::Default,
                                            value: scores.read()[index],
                                            on_value_change: move |next: f64| scores.write()[index] = next,
                                        }
                                    }
                                }
                            }
                        }
                        Textarea {
                            class: "min-h-20",
                            aria_label: "Comment for the host",
                            placeholder: "Anything the host should know",
                            value: comment(),
                            on_value_change: move |next: String| comment.set(next),
                        }
                        div { class: "flex items-center justify-between gap-3",
                            p { class: "text-muted-foreground text-xs tabular-nums", "{left_text}" }
                            Button { disabled: !can_send, onclick: move |_| is_sent.set(true), "Send the review" }
                        }
                    }
                }
            }
        }
    }
}
