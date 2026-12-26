use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowLeftIcon, ChevronRightIcon, TruckIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::textarea::Textarea;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CHOICE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-left transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const SEND_MS: u64 = 1100;

const SHORTEST: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Reason,
    Details,
    Sending,
    Sent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reason {
    title: &'static str,
    hint: &'static str,
    question: &'static str,
}

const REASONS: [Reason; 4] = [
    Reason {
        title: "It never arrived",
        hint: "The tracking says delivered",
        question: "Where should it have been left?",
    },
    Reason {
        title: "Something is broken",
        hint: "Damaged on the way",
        question: "What is damaged, and how was it packed?",
    },
    Reason {
        title: "An item is missing",
        hint: "The box was not complete",
        question: "Which item is not in the box?",
    },
    Reason {
        title: "It is the wrong item",
        hint: "Another colour, size or product",
        question: "What did you receive instead?",
    },
];

fn missing_text_of(text: &str) -> String {
    let written = text.trim().chars().count();
    if written >= SHORTEST {
        return "Enough to look into it.".to_string();
    }
    let left = SHORTEST - written;
    match left {
        1 => "1 more character.".to_string(),
        _ => format!("{left} more characters."),
    }
}

fn is_enough(text: &str) -> bool {
    text.trim().chars().count() >= SHORTEST
}

fn state_label_of(is_reported: bool) -> &'static str {
    if is_reported {
        return "Being looked into";
    }
    "Delivered"
}

fn state_tone_of(is_reported: bool) -> BadgeVariant {
    if is_reported {
        return BadgeVariant::Warning;
    }
    BadgeVariant::Success
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending";
    }
    "Send the report"
}

#[component]
pub fn Drawer04() -> Element {
    let mut step = use_signal(|| Step::Reason);
    let mut reason = use_signal(|| REASONS[0]);
    let mut text = use_signal(String::new);
    let mut is_reported = use_signal(|| false);
    let mut restart = move || {
        step.set(Step::Reason);
        text.set(String::new());
    };
    use_cleanup_effect(move || {
        if step() != Step::Sending {
            return;
        }
        let timer = start_timeout(
            move || {
                is_reported.set(true);
                step.set(Step::Sent);
            },
            SEND_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let is_sending = step() == Step::Sending;
    let current = reason();
    rsx! {
        div { class: CARD,
            div { class: "flex items-start gap-3",
                span { class: "bg-foreground/[0.06] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg",
                    TruckIcon { class: "size-5" }
                }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-sm font-medium", "Desk lamp and two bulbs" }
                    p { class: "text-muted-foreground text-xs", "Parcel PX 4471, Monday 11:20" }
                }
                Badge { variant: state_tone_of(is_reported()), "{state_label_of(is_reported())}" }
            }
            Drawer {
                on_open_change: move |next: bool| {
                    let is_new = step() == Step::Sent;
                    if next && is_new {
                        restart();
                    }
                },
                DrawerTrigger { class: button_variants(ButtonVariant::Outline, ButtonSize::Default),
                    "Report a problem"
                }
                DrawerContent { class: "max-w-md",
                    AnimatedSize {
                        match step() {
                            Step::Reason => rsx! {
                                DrawerHeader {
                                    DrawerTitle { "What went wrong?" }
                                    DrawerDescription { "Pick the closest answer, the next step asks for the details." }
                                }
                                DrawerBody { class: "flex flex-col gap-2 pb-6",
                                    for choice in REASONS {
                                        button {
                                            key: "{choice.title}",
                                            r#type: "button",
                                            class: CHOICE,
                                            onclick: move |_| {
                                                reason.set(choice);
                                                step.set(Step::Details);
                                            },
                                            span { class: "min-w-0 flex-1",
                                                span { class: "block text-[13px] font-medium", "{choice.title}" }
                                                span { class: "text-muted-foreground block text-xs", "{choice.hint}" }
                                            }
                                            ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
                                        }
                                    }
                                }
                            },
                            Step::Details | Step::Sending => rsx! {
                                DrawerHeader {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        class: "-ms-2 w-fit",
                                        disabled: is_sending,
                                        onclick: move |_| step.set(Step::Reason),
                                        ArrowLeftIcon {}
                                        "Another reason"
                                    }
                                    DrawerTitle { "{current.title}" }
                                    DrawerDescription { "{current.question}" }
                                }
                                DrawerBody { class: "flex flex-col gap-2",
                                    Textarea {
                                        class: "min-h-24",
                                        aria_label: current.question,
                                        disabled: is_sending,
                                        value: text(),
                                        on_value_change: move |next: String| text.set(next),
                                    }
                                    p { class: "text-muted-foreground text-xs tabular-nums", "{missing_text_of(&text.read())}" }
                                }
                                DrawerFooter {
                                    Button {
                                        size: ButtonSize::Lg,
                                        disabled: is_sending || !is_enough(&text.read()),
                                        onclick: move |_| step.set(Step::Sending),
                                        "{send_label_of(is_sending)}"
                                    }
                                }
                            },
                            Step::Sent => rsx! {
                                div { class: "flex flex-col items-center gap-3 px-5 pt-4 pb-6 text-center",
                                    DrawnCheck { tone: DrawnCheckTone::Success, class: "size-10" }
                                    DrawerTitle { "The report is in" }
                                    DrawerDescription { "The shop answers within two working days, by email." }
                                    DrawerClose { class: button_variants(ButtonVariant::Outline, ButtonSize::Default),
                                        "Back to the parcel"
                                    }
                                }
                            },
                        }
                    }
                }
            }
            if is_reported() {
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        is_reported.set(false);
                        restart();
                    },
                    "Withdraw the report"
                }
            }
        }
    }
}
