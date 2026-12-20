use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleXIcon, ReceiptIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::REFUND;
use super::session::{Decision, RefundStatus};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn status_key_of(status: RefundStatus) -> &'static str {
    match status {
        RefundStatus::None => "none",
        RefundStatus::Asking => "asking",
        RefundStatus::Issuing => "issuing",
        RefundStatus::Issued => "issued",
        RefundStatus::Denied => "denied",
    }
}

/// On a phone the request sits above the reply box, where it keeps to the
/// amount, the reason and the answer. Enter on the card allows, Escape
/// anywhere in it denies.
#[component]
fn RequestBody(
    #[props(!optional)] pressed: Option<&'static str>,
    is_compact: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    // Focus events do not bubble: this is true only while the card itself
    // holds the focus, as `event.target === event.currentTarget` in React.
    let mut is_card_focused = use_signal(|| false);
    let is_allow_pressed = pressed == Some("allow");
    let allow_class = pressed_solid_of(is_allow_pressed);
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            event.prevent_default();
            on_decide.call(Decision::Denied);
            return;
        }
        let is_on_card = is_card_focused();
        let is_enter = key == Key::Enter;
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.call(Decision::Approved);
        }
    };

    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "aria-labelledby": title_id.clone(),
            "aria-describedby": keys_id.clone(),
            onkeydown: decide_from_keys,
            onfocus: move |_| is_card_focused.set(true),
            onblur: move |_| is_card_focused.set(false),
            class: BODY,
            if is_compact {
                h3 { id: title_id.clone(), class: "sr-only", "Issue this refund" }
            }
            if !is_compact {
                div { class: "flex items-center gap-2.5",
                    span {
                        "aria-hidden": "true",
                        class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
                        ReceiptIcon { class: "size-3.5" }
                    }
                    h3 {
                        id: title_id.clone(),
                        class: "min-w-0 flex-1 text-[13px] font-medium",
                        "Issue this refund"
                    }
                    Badge { variant: BadgeVariant::Warning, "Waiting on you" }
                }
            }
            div { class: "flex flex-wrap items-baseline gap-x-2 gap-y-1",
                span { class: "text-2xl leading-8 font-semibold tabular-nums", "{REFUND.amount}" }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    "to"
                    BrandTile { brand: REFUND.card_brand }
                    "{REFUND.card}"
                }
            }
            if is_compact {
                p { class: "text-muted-foreground truncate text-xs", "{REFUND.reason}" }
            }
            if !is_compact {
                dl { class: "bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-2.5 text-xs",
                    div { class: "flex gap-2",
                        dt { class: "text-muted-foreground w-14 shrink-0", "Reason" }
                        dd { class: "min-w-0", "{REFUND.reason}" }
                    }
                    div { class: "flex gap-2",
                        dt { class: "text-muted-foreground w-14 shrink-0", "Order" }
                        dd { class: "min-w-0 font-mono", "{REFUND.order}" }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_decide.call(Decision::Approved),
                    class: allow_class,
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
                Badge { variant: BadgeVariant::Secondary, class: "ms-auto", "Illustrative" }
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

#[component]
fn ResultGlyph(status: RefundStatus) -> Element {
    if status == RefundStatus::Issuing {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if status == RefundStatus::Denied {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
    }
}

fn result_line_of(status: RefundStatus) -> String {
    if status == RefundStatus::Issuing {
        return format!("Issuing {}", REFUND.amount);
    }
    if status == RefundStatus::Denied {
        return "No refund issued. The reply only says one was asked for".to_string();
    }
    format!("Refunded {} to {}", REFUND.amount, REFUND.card)
}

#[component]
fn ResultLine(status: RefundStatus) -> Element {
    let key = status_key_of(status);
    let line = result_line_of(status);

    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: key, class: "mt-px",
                ResultGlyph { status }
            }
            // Keyed by status in React: the line comes back and fades in.
            for shown_key in [key] {
                p {
                    key: "{shown_key}",
                    class: "min-w-0 transition-opacity duration-300 starting:opacity-0",
                    "{line}"
                }
            }
        }
    }
}

/// One face of the request, fading in or out as the other takes its place.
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

fn face_content_of(
    face: &'static str,
    status: RefundStatus,
    pressed: Option<&'static str>,
    is_compact: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
    if face == REQUEST_FACE {
        return rsx! {
            RequestBody { pressed, is_compact, on_decide }
        };
    }
    rsx! {
        ResultLine { status }
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn RefundRequest(
    status: RefundStatus,
    #[props(!optional)] pressed: Option<&'static str>,
    #[props(default)] is_compact: bool,
    on_decide: EventHandler<Decision>,
    #[props(default)] class: &'static str,
) -> Element {
    let is_asking = status == RefundStatus::Asking;
    let face = view_key_of(is_asking);
    let faces = use_swap(&face, |face: &&'static str| *face);
    let rows = faces.rows();
    let section_class = cn(&[SECTION, class]);

    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            "aria-label": "Refund request",
            class: section_class,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, status, pressed, is_compact, on_decide),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
