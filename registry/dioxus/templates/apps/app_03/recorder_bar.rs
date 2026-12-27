use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BookmarkIcon, MicIcon, PauseIcon, StopIcon, TrashIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::spinner::Spinner;

use super::model::{Phase, clock_of};
use super::store::{Store, act};

const BAR: &str = "bg-popover ring-border hairline-ring pointer-events-auto flex h-14 max-w-full items-center gap-1 rounded-full px-2.5 shadow-[0_12px_32px_-12px_rgb(0_0_0/0.28)] transition-[opacity,translate] duration-200 starting:translate-y-2 starting:opacity-0 motion-reduce:transition-opacity";

fn toggle_label_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "Pause recording";
    }
    "Resume recording"
}

fn dot_tone_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "bg-destructive";
    }
    "bg-muted-foreground/50"
}

#[component]
fn Clock(store: Store) -> Element {
    let phase = store.read().phase;
    let time = clock_of(store.read().live_seconds());
    rsx! {
        div { class: "flex items-center gap-2.5 ps-2 pe-1",
            span { "aria-hidden": "true", class: cn(&["size-2 shrink-0 rounded-full transition-colors duration-150", dot_tone_of(phase)]) }
            span { role: "timer", class: "w-11 text-sm font-medium tabular-nums", "{time}" }
            LevelBars {
                is_active: phase == Phase::Recording,
                count: 14,
                class: "h-6 @max-md:hidden",
            }
        }
    }
}

#[component]
pub fn RecorderBar(store: Store) -> Element {
    let phase = store.read().phase;
    let live = store.read().live;
    let is_live_open = store.read().is_live_open();
    let is_recording = phase == Phase::Recording;
    if phase == Phase::Idle {
        return rsx! {};
    }
    if phase == Phase::Writing {
        return rsx! {
            div { role: "status", class: cn(&[BAR, "gap-2.5 px-5 text-[13px]"]),
                Spinner { class: "size-4" }
                "Writing the summary"
            }
        };
    }
    rsx! {
        div { role: "group", aria_label: "Recorder", class: BAR,
            Clock { store }
            if !is_live_open {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "@max-md:hidden",
                    onclick: move |_| {
                        if let Some(id) = live {
                            act(store, |recorder| recorder.show(id));
                        }
                    },
                    "Show transcript"
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Mark this moment",
                onclick: move |_| act(store, |recorder| recorder.mark()),
                BookmarkIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Discard this recording",
                onclick: move |_| act(store, |recorder| recorder.is_discarding = true),
                TrashIcon {}
            }
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::IconSm,
                aria_label: toggle_label_of(phase),
                onclick: move |_| act(store, |recorder| recorder.toggle()),
                if is_recording {
                    PauseIcon {}
                } else {
                    MicIcon {}
                }
            }
            Button {
                size: ButtonSize::Sm,
                onclick: move |_| act(store, |recorder| recorder.stop()),
                StopIcon {}
                "Finish"
            }
        }
    }
}
