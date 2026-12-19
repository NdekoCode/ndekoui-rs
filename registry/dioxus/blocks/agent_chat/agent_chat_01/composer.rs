use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowUpIcon;
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::ApprovalDecision;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::EMAIL;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15";

const FIELD_SHELL: &str = "has-[textarea:focus-visible]:ring-ring/25 flex items-end gap-2 p-2 transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

const MORPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(4.0),
    ..Target::NONE
};

const MORPH_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const MORPH: PresenceMotion = PresenceMotion {
    initial: MORPH_HIDDEN,
    animate: MORPH_SHOWN,
    exit: FADE_HIDDEN,
    transition: Transition::tween(0.22, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const MORPH_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn morph_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return MORPH_FADE;
    }
    MORPH
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// What the composer shows: the request for a yes, with its title, or the
/// field. A leaving request keeps its title.
#[derive(Clone, PartialEq)]
enum Face {
    Approval(String),
    Field,
}

fn face_of(approval: Option<String>) -> Face {
    let Some(title) = approval else {
        return Face::Field;
    };
    Face::Approval(title)
}

fn face_key_of(face: &Face) -> &'static str {
    match face {
        Face::Approval(_) => "approval",
        Face::Field => "field",
    }
}

/// The email the assistant asks to send, with Deny and Allow.
#[component]
fn ApprovalCard(
    title: String,
    is_allow_pressed: bool,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    let allow_class = pressed_solid_of(is_allow_pressed);
    let classes = cn(&[SHELL, "flex flex-col gap-3 p-3"]);

    rsx! {
        section { aria_label: "Approval needed", class: classes,
            header { class: "flex items-center gap-2.5",
                BrandTile { brand: BrandSlug::Gmail, size: BrandTileSize::Lg }
                h3 { class: "min-w-0 flex-1 truncate text-sm font-medium", "{title}" }
                Badge { variant: BadgeVariant::Warning, "Waiting on you" }
            }
            dl { class: "bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-3 text-[13px]",
                div { class: "flex gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "To" }
                    dd { class: "min-w-0 truncate", "{EMAIL.to}" }
                }
                div { class: "flex gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "Subject" }
                    dd { class: "min-w-0 truncate", "{EMAIL.subject}" }
                }
                div { class: "flex gap-2",
                    dt { class: "text-muted-foreground w-14 shrink-0", "Message" }
                    dd { class: "min-w-0", "{EMAIL.body}" }
                }
            }
            div { class: "flex items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_decide.call(ApprovalDecision::Denied),
                    "Deny"
                }
                Button {
                    r#type: "button",
                    onclick: move |_| on_decide.call(ApprovalDecision::Approved),
                    class: allow_class,
                    "Allow and send"
                }
            }
        }
    }
}

/// Where the person types, sending on Enter while the field can send.
#[component]
fn Field(
    draft: String,
    can_send: bool,
    is_send_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let mut is_mounted = use_signal(|| false);
    let send_class = pressed_solid_of(is_send_pressed);
    let classes = cn(&[SHELL, FIELD_SHELL]);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_value = is_mounted().then_some(draft);
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send {
            on_send.call(());
        }
    };

    rsx! {
        div { class: classes,
            textarea {
                value: shown_value,
                rows: "2",
                aria_label: "Message to the assistant",
                placeholder: "Ask about your accounts",
                oninput: move |event| on_draft_change.call(event.value()),
                onkeydown: handle_keys,
                onmounted: move |_| is_mounted.set(true),
                class: TEXTAREA,
            }
            Button {
                r#type: "button",
                size: ButtonSize::Icon,
                aria_label: "Send the message",
                disabled: !can_send,
                onclick: move |_| on_send.call(()),
                class: send_class,
                ArrowUpIcon {}
            }
        }
    }
}

/// One face of the composer, entering, at rest or leaving.
#[component]
fn FaceRow(
    face: Face,
    presence: PresenceRow,
    motion: PresenceMotion,
    draft: String,
    can_send: bool,
    is_send_pressed: bool,
    is_allow_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = match face {
        Face::Approval(title) => rsx! {
            ApprovalCard { title, is_allow_pressed, on_decide }
        },
        Face::Field => rsx! {
            Field {
                draft,
                can_send,
                is_send_pressed,
                on_draft_change,
                on_send,
            }
        },
    };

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

/// The request for a yes takes the place of the field, where the person was
/// typing, and gives it back.
#[component]
pub fn Composer(
    approval: Option<String>,
    draft: String,
    can_send: bool,
    pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let morph = morph_of(should_reduce_motion());
    let face = face_of(approval);
    let swap = use_swap(&face, face_key_of);
    let rows = swap.rows();
    let is_send_pressed = pressed == Some("send");
    let is_allow_pressed = pressed == Some("allow");

    rsx! {
        AnimatedSize {
            for row in rows {
                FaceRow {
                    key: "{row.key}",
                    face: row.item,
                    presence: row.presence,
                    motion: morph,
                    draft: draft.clone(),
                    can_send,
                    is_send_pressed,
                    is_allow_pressed,
                    on_draft_change,
                    on_send,
                    on_decide,
                }
            }
        }
    }
}
