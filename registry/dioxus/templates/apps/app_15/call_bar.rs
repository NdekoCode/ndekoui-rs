use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, MicIcon, MicOffIcon, PhoneIcon, PhoneOffIcon, VideoIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger, Side,
};

use super::face::Face;
use super::model::{ME, Office, STATUSES, clock_of, room_of};

const BAR: &str = "bg-card hairline-ring ring-border mx-3 mb-3 flex shrink-0 items-center gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ME_BUTTON: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex min-w-0 cursor-pointer items-center gap-2.5 rounded-lg p-1 pr-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn mic_label_of(has_mic: bool) -> &'static str {
    if has_mic {
        return "Mute yourself";
    }
    "Turn the microphone on"
}

fn camera_label_of(has_camera: bool) -> &'static str {
    if has_camera {
        return "Turn the camera off";
    }
    "Turn the camera on"
}

fn tool_look_of(is_on: bool) -> ButtonVariant {
    if is_on {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

#[component]
fn MyStatus(office: Signal<Office>) -> Element {
    let mut office = office;
    let status = office.read().status;
    let room = room_of(office.read().my_room).name;
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: ME_BUTTON, aria_label: "Your status: {status.label()}",
                Face { name: ME, status }
                span { class: "min-w-0",
                    span { class: "block truncate text-[13px] font-medium", "You are in {room}" }
                    span { class: "text-muted-foreground block truncate text-xs", "{status.label()}" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-52",
                DropdownMenuRadioGroup {
                    value: status.label(),
                    on_value_change: move |label: String| office.write().change_status(&label),
                    for choice in STATUSES {
                        DropdownMenuRadioItem {
                            key: "{choice.label()}",
                            value: choice.label(),
                            close_on_click: true,
                            span { class: cn(&["size-2 rounded-full", choice.dot()]) }
                            "{choice.label()}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CallTools(seconds: u32, office: Signal<Office>) -> Element {
    let mut office = office;
    let has_mic = office.read().has_mic;
    let has_camera = office.read().has_camera;
    rsx! {
        span { class: "text-muted-foreground hidden px-2 text-xs tabular-nums @lg:inline", "{clock_of(seconds)}" }
        Button {
            variant: tool_look_of(has_mic),
            size: ButtonSize::Icon,
            aria_label: mic_label_of(has_mic),
            aria_pressed: "{has_mic}",
            "aria-keyshortcuts": "M",
            onclick: move |_| office.write().toggle_mic(),
            if has_mic {
                MicIcon {}
            } else {
                MicOffIcon {}
            }
        }
        Button {
            variant: tool_look_of(has_camera),
            size: ButtonSize::Icon,
            aria_label: camera_label_of(has_camera),
            aria_pressed: "{has_camera}",
            "aria-keyshortcuts": "V",
            onclick: move |_| office.write().toggle_camera(),
            VideoIcon {}
        }
        Button {
            variant: ButtonVariant::Outline,
            class: "text-destructive-ink",
            onclick: move |_| office.write().leave_call(),
            PhoneOffIcon {}
            span { class: "sr-only @lg:not-sr-only", "Leave the call" }
        }
    }
}

#[component]
pub fn CallBar(office: Signal<Office>) -> Element {
    let mut office = office;
    let call = office.read().call;
    let can_call = office.read().can_call();
    rsx! {
        div { role: "group", aria_label: "You", class: BAR,
            MyStatus { office }
            div { class: "ml-auto flex items-center gap-1",
                if let Some(seconds) = call {
                    CallTools { seconds, office }
                } else {
                    Button {
                        variant: ButtonVariant::Outline,
                        disabled: !can_call,
                        onclick: move |_| office.write().join_call(),
                        PhoneIcon {}
                        span { class: "sr-only @lg:not-sr-only", "Join the call" }
                    }
                }
            }
        }
    }
}
