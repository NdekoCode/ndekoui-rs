use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleXIcon, ShareIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_id;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::{KEPT_LINE, MEMO_TITLE, RECEIVERS, SHARED_LINE};
use super::session::{Decision, Stage};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

/// How many people a share reaches, in words.
pub fn people_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn stage_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "idle",
        Stage::Researching => "researching",
        Stage::Answering => "answering",
        Stage::Answered => "answered",
        Stage::Asking => "asking",
        Stage::Sharing => "sharing",
        Stage::Shared => "shared",
        Stage::Kept => "kept",
    }
}

/// Who receives the memo, with Allow and Deny. Enter on the card allows,
/// Escape anywhere in it denies.
#[component]
fn RequestBody(pressed: Option<&'static str>, on_decide: EventHandler<Decision>) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    let people = people_of(RECEIVERS.len());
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
            div { class: "flex items-center gap-2.5",
                span {
                    "aria-hidden": "true",
                    class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
                    ShareIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { id: title_id, class: "text-sm font-medium", "Share the memo with {people}" }
                    span { class: "text-muted-foreground truncate text-xs", "{MEMO_TITLE}" }
                }
                Badge {
                    variant: BadgeVariant::Warning,
                    class: "hidden @md:inline-flex",
                    "Waiting on you"
                }
            }
            ul {
                "aria-label": "Who will receive it",
                class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5",
                for person in RECEIVERS.iter() {
                    li {
                        key: "{person.name}",
                        class: "flex items-center gap-2.5",
                        Avatar { class: "size-6", seed: person.name }
                        span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                            "{person.name}"
                        }
                        span { class: "text-muted-foreground shrink-0 text-xs", "{person.role}" }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs leading-5",
                "Each of them gets a link and can comment. Nothing is sent before you allow it."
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
fn ResultGlyph(stage: Stage) -> Element {
    if stage == Stage::Sharing {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if stage == Stage::Kept {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
    }
}

fn result_line_of(stage: Stage) -> &'static str {
    if stage == Stage::Sharing {
        return "Sharing the memo";
    }
    if stage == Stage::Kept {
        return KEPT_LINE;
    }
    SHARED_LINE
}

/// The trace a decision leaves: the memo being shared, shared, or kept.
#[component]
fn ResultLine(stage: Stage) -> Element {
    let key = stage_key_of(stage);
    let line = result_line_of(stage);

    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: key, class: "mt-px",
                ResultGlyph { stage }
            }
            // Keyed by stage in React: the line comes back and fades in.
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
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    if face == REQUEST_FACE {
        return rsx! {
            RequestBody { pressed, on_decide }
        };
    }
    rsx! {
        ResultLine { stage }
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn ShareRequest(
    stage: Stage,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let is_asking = stage == Stage::Asking;
    let face = view_key_of(is_asking);
    let faces = use_swap(&face, |face: &&'static str| *face);
    let rows = faces.rows();

    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            "aria-label": "Request to share the memo",
            class: SECTION,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, stage, pressed, on_decide),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
