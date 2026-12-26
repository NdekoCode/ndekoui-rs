use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{PhoneIcon, PhoneOffIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STAGE: &str =
    "relative flex h-8 items-center gap-3 text-[13px] transition-opacity duration-200";

const DOT: &str = "size-2 rounded-full transition-[background-color,scale] duration-200";

const STAGE_MS: u64 = 1500;

const STAGES: [&str; 3] = [
    "Your phone rings first",
    "Then the workshop rings",
    "You are both on the line",
];

fn stage_tone_of(index: usize, reached: usize) -> &'static str {
    if index <= reached {
        return "opacity-100";
    }
    "opacity-45"
}

fn dot_tone_of(index: usize, reached: usize) -> &'static str {
    if index < reached {
        return "bg-success";
    }
    if index == reached {
        return "bg-primary scale-125";
    }
    "bg-foreground/20"
}

fn title_of(stage: Option<usize>) -> &'static str {
    match stage {
        None => "Talk to the workshop now",
        Some(stage) if stage + 1 < STAGES.len() => "Placing the call",
        Some(_) => "Connected to the workshop",
    }
}

#[component]
pub fn PhoneInput04() -> Element {
    let mut phone = use_signal(|| PhoneNumber::new("DE", ""));
    let mut stage = use_signal(|| None::<usize>);
    use_cleanup_effect(move || {
        let Some(current) = stage() else {
            return;
        };
        let is_last = current + 1 == STAGES.len();
        if is_last {
            return;
        }
        let timer = start_timeout(move || stage.set(Some(current + 1)), STAGE_MS);
        on_cleanup(move || timer.clear());
    });
    let call = move |event: FormEvent| {
        event.prevent_default();
        if phone.read().is_complete() {
            stage.set(Some(0));
        }
    };
    let number = phone.read().international();
    rsx! {
        section { aria_label: "Call the workshop", class: CARD,
            h3 { "aria-live": "polite", class: "text-sm font-medium", "{title_of(stage())}" }
            AnimatedSize {
                if let Some(reached) = stage() {
                    div { class: "flex flex-col gap-3 pt-3 transition-opacity duration-200 starting:opacity-0",
                        ol {
                            for (index , text) in STAGES.into_iter().enumerate() {
                                li { key: "{text}", class: cn(&[STAGE, stage_tone_of(index, reached)]),
                                    span { "aria-hidden": "true", class: cn(&[DOT, dot_tone_of(index, reached)]) }
                                    "{text}"
                                }
                            }
                        }
                        p { class: "text-muted-foreground text-xs tabular-nums", "Calling {number}" }
                        Button { variant: ButtonVariant::Destructive, onclick: move |_| stage.set(None),
                            PhoneOffIcon {}
                            "Hang up"
                        }
                    }
                } else {
                    form { class: "flex flex-col gap-4 pt-1 transition-opacity duration-200 starting:opacity-0", onsubmit: call,
                        p { class: "text-muted-foreground text-xs", "We call you, so the call is free for you." }
                        PhoneInput {
                            label: "Your number",
                            value: phone(),
                            on_value_change: move |next: PhoneNumber| phone.set(next),
                        }
                        Button { r#type: "submit", disabled: !phone.read().is_complete(),
                            PhoneIcon {}
                            "Call me now"
                        }
                    }
                }
            }
        }
    }
}
