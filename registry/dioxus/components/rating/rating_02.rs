use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::rating::{Rating, RatingSize};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col items-center rounded-xl p-5 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const REASON: &str = "hairline-ring ring-border hover:bg-foreground/5 focus-visible:ring-ring/25 h-8 cursor-pointer rounded-full px-3 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const REASON_ON: &str = "bg-primary/10 text-primary-ink ring-primary/40";

const LOW_REASONS: [&str; 4] = ["Late", "Cold food", "Wrong door", "Item missing"];

const HIGH_REASONS: [&str; 4] = ["On time", "Careful", "Friendly", "Followed the note"];

const LOW_LIMIT: f64 = 3.0;

fn question_of(score: f64) -> &'static str {
    if score == 0.0 {
        return "How was the delivery?";
    }
    if score <= LOW_LIMIT {
        return "What should have gone better?";
    }
    "What did Kofi do well?"
}

fn reasons_of(score: f64) -> [&'static str; 4] {
    if score <= LOW_LIMIT {
        return LOW_REASONS;
    }
    HIGH_REASONS
}

fn toggled(mut picked: Vec<&'static str>, reason: &'static str) -> Vec<&'static str> {
    if picked.contains(&reason) {
        picked.retain(|listed| *listed != reason);
        return picked;
    }
    picked.push(reason);
    picked
}

fn message_of(is_sent: bool, score: f64) -> &'static str {
    if !is_sent {
        return "";
    }
    if score <= LOW_LIMIT {
        return "Sorry about that. The kitchen sees this today.";
    }
    "Thank you. Kofi will see it after the shift."
}

fn tone_of(is_on: bool) -> &'static str {
    if is_on {
        return REASON_ON;
    }
    ""
}

#[component]
pub fn Rating02() -> Element {
    let mut score = use_signal(|| 0.0_f64);
    let mut picked = use_signal(Vec::<&'static str>::new);
    let mut is_sent = use_signal(|| false);
    let has_score = score() > 0.0;
    let message = message_of(is_sent(), score());
    let mut rate = move |next: f64| {
        let was_low = score() <= LOW_LIMIT;
        let is_low = next <= LOW_LIMIT;
        if was_low != is_low {
            picked.set(Vec::new());
        }
        score.set(next);
    };
    rsx! {
        section { aria_label: "Rate the delivery", class: CARD,
            Avatar { seed: "Kofi Barend", class: "size-14" }
            p { class: "text-muted-foreground mt-2 text-xs", "Kofi Barend, order 2291" }
            h3 { class: "mt-3 mb-3 text-sm font-medium text-balance", "{question_of(score())}" }
            Rating {
                label: "Delivery",
                size: RatingSize::Lg,
                value: score(),
                disabled: is_sent(),
                on_value_change: move |next: f64| rate(next),
            }
            AnimatedSize { class: "w-full",
                if is_sent() {
                    div { class: "flex flex-col items-center gap-3 pt-4 transition-opacity duration-200 starting:opacity-0",
                        p { class: "text-[13px] text-pretty", "{message}" }
                        Button { onclick: move |_| is_sent.set(false), "Change my answer" }
                    }
                } else if has_score {
                    div { class: "flex flex-col items-center gap-4 pt-4 transition-opacity duration-200 starting:opacity-0",
                        div { role: "group", aria_label: "Reasons", class: "flex flex-wrap justify-center gap-2",
                            for reason in reasons_of(score()) {
                                button {
                                    key: "{reason}",
                                    r#type: "button",
                                    aria_pressed: "{picked.read().contains(&reason)}",
                                    class: cn(&[REASON, tone_of(picked.read().contains(&reason))]),
                                    onclick: move |_| {
                                        let next = toggled(picked.cloned(), reason);
                                        picked.set(next);
                                    },
                                    "{reason}"
                                }
                            }
                        }
                        Button { onclick: move |_| is_sent.set(true), "Send my rating" }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
