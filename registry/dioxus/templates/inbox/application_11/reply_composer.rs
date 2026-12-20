use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, SendIcon, UndoIcon};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::EMPTY_SEND_HINT;
use super::draft_card::DraftCard;
use super::session::{DraftStatus, SendStatus, TicketLive};

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex flex-col rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const FIELD: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[9lh] min-h-[2lh] resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

/// The gap under the draft sits inside what resizes, so an empty draft area
/// takes no room at all.
const TRACE: &str = "text-muted-foreground mb-2 flex min-h-7 items-center gap-1.5 px-1 text-xs transition-opacity duration-300 starting:opacity-0";

/// Where `NUDGE` takes the id of the hint.
const ID_SLOT: &str = "__ID__";

/// `NUDGE`: shakes the hint once, as motion's `x` keyframes over 0.28
/// seconds, once the page has drawn it.
const NUDGE: &str = r#"
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
requestAnimationFrame(() => {
  document.getElementById(__ID__)?.animate(frames, { duration: 280 });
});
"#;

const fn morph_state_of(send: SendStatus) -> MorphState {
    match send {
        SendStatus::Idle => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Sent => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn described_by_of(shows_hint: bool, hint_id: &str) -> Option<String> {
    if shows_hint {
        return Some(hint_id.to_string());
    }
    None
}

fn placeholder_of(draft: DraftStatus) -> &'static str {
    if draft == DraftStatus::Streaming {
        return "The copilot is drafting a reply";
    }
    "Write a reply"
}

/// A refused send nudges its reason once. Reduced motion keeps it still.
fn use_nudge_on_refusal(empty_sends: u32, shows_hint: bool, hint_id: String) {
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server.
    let nudge = use_reactive((&empty_sends, &shows_hint), move |(count, shows_hint)| {
        let is_still = should_reduce_motion();
        let is_refusal = count > 0;
        let can_nudge = is_refusal && shows_hint;
        if !can_nudge || is_still {
            return;
        }
        let id = format!("{hint_id:?}");
        let source = NUDGE.replace(ID_SLOT, &id);
        let _ = document::eval(&source);
    });
    use_effect(nudge);
}

/// The draft card while it streams and waits, then a line that keeps a
/// trace of what happened to it.
#[component]
fn DraftArea(
    draft: DraftStatus,
    is_active: bool,
    is_insert_pressed: bool,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
    on_restore: EventHandler<()>,
) -> Element {
    let is_streaming = draft == DraftStatus::Streaming;
    let shows_card = is_streaming || draft == DraftStatus::Ready;
    if shows_card {
        return rsx! {
            div { class: "pb-2",
                DraftCard {
                    is_streaming,
                    is_active,
                    is_insert_pressed,
                    on_insert,
                    on_edit,
                    on_discard,
                }
            }
        };
    }
    if draft == DraftStatus::Inserted {
        return rsx! {
            p { class: TRACE,
                CircleCheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                "Draft inserted. Read it through before you send"
            }
        };
    }
    if draft == DraftStatus::Discarded {
        return rsx! {
            p { class: TRACE,
                "Draft discarded"
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-draft-restore": "true",
                    onclick: move |_| on_restore.call(()),
                    class: "text-muted-foreground h-6 px-1.5",
                    UndoIcon { class: "size-3.5" }
                    "Restore"
                }
            }
        };
    }
    rsx! {}
}

/// The draft arrives in the box a person answers from, above the field it
/// will be inserted into.
#[component]
pub fn ReplyComposer(
    live: TicketLive,
    draft: DraftStatus,
    shows_send_hint: bool,
    empty_sends: u32,
    is_active: bool,
    is_insert_pressed: bool,
    is_send_pressed: bool,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
    on_restore: EventHandler<()>,
) -> Element {
    let hint_id = use_id();
    use_nudge_on_refusal(empty_sends, shows_send_hint, hint_id.clone());
    let send_state = morph_state_of(live.send);
    let send_class = pressed_solid_of(is_send_pressed);
    let is_invalid = shows_send_hint.to_string();
    let described_by = described_by_of(shows_send_hint, &hint_id);
    let placeholder = placeholder_of(draft);
    let send_from_keys = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let has_modifier = modifiers.meta() || modifiers.ctrl();
        let is_send_key = event.key() == Key::Enter && has_modifier;
        if !is_send_key {
            return;
        }
        event.prevent_default();
        on_send.call(());
    };

    rsx! {
        div { class: SHELL,
            AnimatedSize {
                DraftArea {
                    draft,
                    is_active,
                    is_insert_pressed,
                    on_insert,
                    on_edit,
                    on_discard,
                    on_restore,
                }
            }
            textarea {
                "data-reply-field": "true",
                value: live.reply.clone(),
                rows: "2",
                "aria-label": "Reply to the customer",
                "aria-invalid": is_invalid,
                "aria-describedby": described_by,
                placeholder,
                oninput: move |event| on_type.call(event.value()),
                onkeydown: send_from_keys,
                class: FIELD,
            }
            div { class: "flex min-h-7 items-center gap-2 pt-2",
                div { class: "min-w-0 flex-1 px-1.5",
                    if shows_send_hint {
                        p {
                            id: hint_id,
                            class: "text-destructive-ink text-xs",
                            "{EMPTY_SEND_HINT}"
                        }
                    }
                    if !shows_send_hint {
                        p { class: "text-muted-foreground hidden items-center gap-1.5 text-xs @md:flex",
                            KbdGroup { "aria-hidden": "true",
                                Kbd { "Ctrl" }
                                Kbd { "Enter" }
                            }
                            span { class: "sr-only", "Control or Command with Enter" }
                            "sends"
                        }
                    }
                }
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    "data-reply-send": "true",
                    state: send_state,
                    labels: send_labels(),
                    idle_icon: rsx! {
                        SendIcon {}
                    },
                    onclick: move |_| on_send.call(()),
                    class: send_class,
                }
            }
        }
    }
}
