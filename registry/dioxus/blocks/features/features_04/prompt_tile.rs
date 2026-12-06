use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowUpIcon, CircleDashedIcon, LoaderIcon};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::textarea::Textarea;

use super::data::{PROMPT, TILES};
use super::session::TrayStatus;
use super::tile::Tile;

fn tray_line_entry_of(tray_status: TrayStatus) -> &'static str {
    match tray_status {
        TrayStatus::Idle => "Ready for a prompt",
        TrayStatus::Reading => "Reading 3 files",
        TrayStatus::Planned => "Plan ready, 4 steps",
    }
}

fn tray_status_text(tray_status: TrayStatus) -> &'static str {
    match tray_status {
        TrayStatus::Idle => "idle",
        TrayStatus::Reading => "reading",
        TrayStatus::Planned => "planned",
    }
}

#[component]
fn TrayGlyph(tray: TrayStatus) -> Element {
    if tray == TrayStatus::Planned {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        };
    }
    if tray == TrayStatus::Reading {
        return rsx! {
            LoaderIcon { class: "text-info-foreground size-4 animate-spin" }
        };
    }
    rsx! {
        CircleDashedIcon { class: "size-4" }
    }
}

#[component]
pub fn PromptTile(
    prompt: String,
    tray: TrayStatus,
    is_send_pressed: bool,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let is_empty = prompt.trim().to_string().is_empty();
    let line = tray_line_entry_of(tray);
    let copy = &TILES.prompt;
    let class = cn(&["absolute end-2 bottom-2", pressed_solid_of(is_send_pressed)]);
    let swap_key = tray_status_text(tray);
    let send_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key().to_string() == "Enter";
        let is_plain = !event.modifiers().shift();
        let has_text = !is_empty;
        if is_enter && is_plain && has_text {
            event.prevent_default();
            on_send.call(());
        }
    };
    rsx! {
        Tile { copy,
            div { class: "flex flex-col gap-2",
                div { class: "relative",
                    Textarea {
                        rows: "3",
                        value: "{prompt}",
                        placeholder: PROMPT.placeholder,
                        aria_label: PROMPT.label,
                        on_value_change: move |event: String| on_type.call(event.clone()),
                        onkeydown: send_on_enter,
                        class: "min-h-24 pe-12 text-[13px]",
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::IconSm,
                        aria_label: "Send the prompt",
                        disabled: is_empty,
                        onclick: move |_| on_send.call(()),
                        class,
                        ArrowUpIcon {
                        }
                    }
                }
                p {
                    aria_label: "Status",
                    class: "text-muted-foreground flex h-6 items-center px-1 text-xs",
                    Swap { swap_key: "{swap_key}",
                        span { class: "flex items-center gap-1.5",
                            TrayGlyph { tray }
                            span { "{line}" }
                        }
                    }
                }
            }
        }
    }
}
