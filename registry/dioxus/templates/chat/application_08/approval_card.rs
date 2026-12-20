use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleXIcon;
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_id;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::wash::Wash;

use super::data::{
    DECLINED_LINE, FORWARDER_NAME, FORWARDER_ROLE, REQUEST_ACCESS, REQUEST_FILE, REQUEST_REASON,
};
use super::session::{Decision, RequestView};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 relative isolate flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

/// Escape anywhere in the card denies; Enter on the card itself allows.
/// Enter on a button presses that button, which keeps it from the card.
fn decide_from_keys(event: &KeyboardEvent, on_decide: EventHandler<Decision>) {
    let key = event.key();
    if key == Key::Escape {
        event.prevent_default();
        on_decide.call(Decision::Denied);
        return;
    }
    if key == Key::Enter {
        event.prevent_default();
        on_decide.call(Decision::Approved);
    }
}

/// Enter on a button presses that button: only Enter on the card itself
/// allows.
fn keep_enter_on_button(event: &KeyboardEvent) {
    if event.key() == Key::Enter {
        event.stop_propagation();
    }
}

/// The request, with its two answers: Enter on the card allows it, and
/// Escape anywhere in it denies it.
#[component]
fn RequestBody(pressed: Option<&'static str>, on_decide: EventHandler<Decision>) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    let is_allow_pressed = pressed == Some("allow");
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            aria_labelledby: title_id.clone(),
            aria_describedby: keys_id.clone(),
            onkeydown: move |event: KeyboardEvent| decide_from_keys(&event, on_decide),
            class: BODY,
            Wash { color: "var(--warning)" }
            div { class: "flex items-center gap-2.5",
                BrandTile {
                    brand: BrandSlug::GoogleDrive,
                    size: BrandTileSize::Lg,
                    title: "Google Drive",
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { id: title_id, class: "text-sm font-medium", "Read a file shared with you" }
                    span { class: "text-muted-foreground truncate text-xs", "{REQUEST_FILE}" }
                }
                Badge {
                    variant: BadgeVariant::Warning,
                    class: "hidden @md:inline-flex",
                    "Waiting on you"
                }
            }
            dl { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5 text-xs",
                div { class: "flex items-center gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "Owner" }
                    dd { class: "flex min-w-0 items-center gap-1.5",
                        Avatar { seed: FORWARDER_NAME, class: "size-5" }
                        span { class: "min-w-0 truncate",
                            "{FORWARDER_NAME}"
                            span { class: "text-muted-foreground", ", {FORWARDER_ROLE}" }
                        }
                    }
                }
                div { class: "flex gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "Access" }
                    dd { class: "min-w-0", "{REQUEST_ACCESS}" }
                }
                div { class: "flex gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "Why" }
                    dd { class: "min-w-0", "{REQUEST_REASON}" }
                }
            }
            div {
                class: "flex flex-wrap items-center gap-2",
                onkeydown: move |event: KeyboardEvent| keep_enter_on_button(&event),
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_decide.call(Decision::Approved),
                    class: pressed_solid_of(is_allow_pressed),
                    "Allow"
                    Kbd { class: "ms-0.5", "Enter" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_decide.call(Decision::Denied),
                    "Deny"
                    Kbd { class: "ms-0.5", "Esc" }
                }
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

fn glyph_of(view: RequestView) -> Element {
    if view == RequestView::Reading {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if view == RequestView::Read {
        return rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        };
    }
    rsx! {
        CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
    }
}

fn result_line_of(view: RequestView) -> &'static str {
    if view == RequestView::Reading {
        return "Reading the rate sheet";
    }
    if view == RequestView::Read {
        return "Allowed. The rate sheet was read, with two quotes in it";
    }
    if view == RequestView::Denied {
        return DECLINED_LINE;
    }
    "Not answered. The run was stopped before the sheet was read"
}

/// What came of the request. The line is keyed by its view, so it mounts
/// again and fades in each time.
#[component]
fn ResultLine(view: RequestView) -> Element {
    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: view.key(), class: "mt-px", {glyph_of(view)} }
            for shown in [view] {
                p {
                    key: "{shown.key()}",
                    class: "min-w-0 transition-opacity duration-300 starting:opacity-0",
                    "{result_line_of(shown)}"
                }
            }
        }
    }
}

fn view_key_of(is_asking: &bool) -> &'static str {
    if *is_asking {
        return "request";
    }
    "result"
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// The assistant's request to read the forwarder's rate sheet, which
/// gives way to what came of it once a person answers.
#[component]
pub fn ApprovalCard(
    view: RequestView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let is_asking = view == RequestView::Asking;
    let faces = use_swap(&is_asking, view_key_of);
    let rows = faces.rows();
    let content_of = move |is_request: bool| {
        if is_request {
            return rsx! {
                RequestBody { pressed, on_decide }
            };
        }
        rsx! {
            ResultLine { view }
        }
    };
    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            aria_label: "Request to read the rate sheet",
            class: CARD,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: content_of(row.item),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
