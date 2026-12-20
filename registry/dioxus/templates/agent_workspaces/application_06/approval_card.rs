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
    DECLINED_LINE, REMINDER_PREVIEW, REQUEST_RECIPIENTS, SENT_LINE, StepId, UNPAID_TOTAL,
};
use super::session::{Decision, StepStatus, Turn, TurnStage};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 relative isolate flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

/// Where the request to send the reminders stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestView {
    None,
    Asking,
    Sending,
    Sent,
    Denied,
}

fn is_reminders_done(turn: &Turn) -> bool {
    let mut steps = turn.steps.iter();
    let run = steps.find(|candidate| candidate.id == StepId::Reminders);
    run.is_some_and(|found| found.status == StepStatus::Done)
}

/// The request while it waits, then a line that keeps a trace of the
/// decision.
pub fn request_view_of(turn: &Turn) -> RequestView {
    if turn.stage == TurnStage::Asking {
        return RequestView::Asking;
    }
    match turn.decision {
        Some(Decision::Denied) => RequestView::Denied,
        Some(Decision::Approved) if is_reminders_done(turn) => RequestView::Sent,
        Some(Decision::Approved) => RequestView::Sending,
        None => RequestView::None,
    }
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn request_key_of(request: RequestView) -> &'static str {
    match request {
        RequestView::None => "none",
        RequestView::Asking => "asking",
        RequestView::Sending => "sending",
        RequestView::Sent => "sent",
        RequestView::Denied => "denied",
    }
}

/// What would be sent and to whom, with Allow and Deny. Enter on the card
/// allows, Escape anywhere in it denies.
#[component]
fn RequestBody(
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    let others = UNPAID_TOTAL.count - REQUEST_RECIPIENTS.len();
    let first = REQUEST_RECIPIENTS[0].name;
    let second = REQUEST_RECIPIENTS[1].name;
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
            Wash { color: "var(--warning)" }
            div { class: "flex items-center gap-2.5",
                BrandTile {
                    brand: BrandSlug::WhatsApp,
                    size: BrandTileSize::Lg,
                    title: "WhatsApp",
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { id: title_id, class: "text-sm font-medium",
                        "Send {UNPAID_TOTAL.count} reminders on WhatsApp"
                    }
                    span { class: "text-muted-foreground truncate text-xs",
                        "One message to each customer"
                    }
                }
                Badge {
                    variant: BadgeVariant::Warning,
                    class: "hidden @md:inline-flex",
                    "Waiting on you"
                }
            }
            div { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5 text-xs",
                p { class: "flex items-center gap-1.5",
                    span { class: "flex items-center -space-x-1.5",
                        for person in REQUEST_RECIPIENTS {
                            Avatar {
                                key: "{person.name}",
                                seed: person.name,
                                class: "ring-card size-5 ring-2",
                            }
                        }
                    }
                    span { class: "text-muted-foreground min-w-0 truncate",
                        "{first}, {second} and {others} more"
                    }
                }
                p { class: "leading-relaxed", "{REMINDER_PREVIEW}" }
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
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

/// The mark beside the trace: a spinner, a cross or a drawn check.
#[component]
fn ResultGlyph(request: RequestView) -> Element {
    if request == RequestView::Sending {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if request == RequestView::Denied {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
    }
}

fn result_line_of(request: RequestView) -> String {
    if request == RequestView::Sending {
        return format!("Sending {} reminders", UNPAID_TOTAL.count);
    }
    if request == RequestView::Denied {
        return DECLINED_LINE.to_string();
    }
    SENT_LINE.to_string()
}

/// The trace a decision leaves: what is being sent, what was, or that
/// nothing was.
#[component]
fn ResultLine(request: RequestView) -> Element {
    let key = request_key_of(request);
    let line = result_line_of(request);

    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: key, class: "mt-px",
                ResultGlyph { request }
            }
            // Keyed by view in React: the line comes back and fades in.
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

fn face_content_of(
    face: &'static str,
    request: RequestView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    if face == REQUEST_FACE {
        return rsx! {
            RequestBody { pressed, on_decide }
        };
    }
    rsx! {
        ResultLine { request }
    }
}

/// The request resizes into one line that says what was sent, or that
/// nothing was.
#[component]
pub fn ApprovalCard(
    request: RequestView,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let is_asking = request == RequestView::Asking;
    let face = view_key_of(is_asking);
    let faces = use_swap(&face, |face: &&'static str| *face);
    let rows = faces.rows();

    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            "aria-label": "Request to send the reminders",
            class: SECTION,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, request, pressed, on_decide),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
