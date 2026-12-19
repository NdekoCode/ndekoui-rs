use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowLeftIcon, ArrowRightIcon, BookOpenIcon, CheckIcon, RefreshCwIcon, SendIcon, UndoIcon,
};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::textarea::Textarea;

use super::data::{Conversation, ME, TopicId, WRITER, articles_of, topic_label_of};
use super::session::{ConversationLive, SendStatus, draft_of};

/// How long one word of a rewritten draft takes to follow the one before
/// it.
const WORD_MS: u32 = 40;

const SOURCE: &str = "bg-card dark:bg-foreground/[0.06] flex h-6 max-w-full items-center gap-1.5 rounded-full ps-2 pe-2.5 text-xs";

const BACK: &str = "text-muted-foreground -ms-1.5 shrink-0 @3xl:hidden";

const HEADING: &str = "focus-visible:ring-ring/25 rounded-sm text-sm leading-7 font-medium text-balance outline-none focus-visible:ring-[3px]";

const MESSAGE: &str =
    "bg-foreground/[0.06] rounded-2xl rounded-es-md px-3.5 py-2 text-[13px] leading-relaxed";

const SENT: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-[13px] leading-relaxed whitespace-pre-line shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn send_state_of(status: SendStatus) -> MorphState {
    match status {
        SendStatus::Open => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Handled => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn topic_variant_of(topic: TopicId) -> BadgeVariant {
    if topic == TopicId::Urgent {
        return BadgeVariant::Destructive;
    }
    BadgeVariant::Secondary
}

/// Draft 2 of 2 while the words are the agent's, and whose they are once a
/// person changed them.
fn version_line_of(conversation: &Conversation, live: &ConversationLive) -> String {
    if live.edited.is_some() {
        return String::from("Edited by you");
    }
    let number = live.variant + 1;
    let count = conversation.drafts.len();
    format!("Draft {number} of {count}")
}

fn editing_text_of(live: &ConversationLive) -> String {
    let editing = live.editing.clone();
    editing.unwrap_or_default()
}

/// The reply the agent drafted, the articles it is drawn from, and what a
/// person can do with it: send, edit or rewrite.
#[component]
fn DraftCard(
    conversation: &'static Conversation,
    live: ConversationLive,
    is_streaming: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_send: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_type: EventHandler<String>,
    on_save: EventHandler<()>,
    on_cancel: EventHandler<()>,
    on_regenerate: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let label_for = field_id.clone();
    let is_editing = live.editing.is_some();
    let is_sending = live.status == SendStatus::Sending;
    let editing_text = editing_text_of(&live);
    let is_empty = editing_text.trim().is_empty();
    let version_line = version_line_of(conversation, &live);
    let draft = draft_of(conversation, &live);
    let send_state = send_state_of(live.status);
    let sources = articles_of(conversation);
    let is_send_pressed = pressed == Some("send");
    let send_class = pressed_solid_of(is_send_pressed);
    let is_edit_pressed = pressed == Some("edit");
    let edit_class = pressed_quiet_of(is_edit_pressed);
    let is_regenerate_pressed = pressed == Some("regenerate");
    let regenerate_class = cn(&[
        "text-muted-foreground",
        pressed_quiet_of(is_regenerate_pressed),
    ]);
    let is_save_pressed = pressed == Some("save");
    let save_class = pressed_solid_of(is_save_pressed);
    rsx! {
        section {
            aria_label: "Draft reply",
            class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3.5",
            header { class: "flex items-center gap-2",
                MeshTile { seed: WRITER.name, color: series_color_of(WRITER.series) }
                h3 { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                    "Draft by {WRITER.name}"
                }
                Swap {
                    swap_key: version_line.clone(),
                    class: "text-muted-foreground text-xs tabular-nums",
                    "{version_line}"
                }
            }
            // A rewritten draft arrives as a new text, so its words fade in
            // again.
            if !is_editing {
                for rewrites in [live.rewrites] {
                    p {
                        key: "{rewrites}",
                        class: "text-[13px] leading-relaxed whitespace-pre-line",
                        StreamedInk {
                            text: draft.clone(),
                            is_streaming,
                            word_ms: WORD_MS,
                        }
                    }
                }
            }
            if is_editing {
                div { class: "flex flex-col gap-1.5",
                    label { r#for: label_for, class: "sr-only", "Reply to {conversation.customer}" }
                    Textarea {
                        id: field_id,
                        "data-draft-field": "true",
                        value: editing_text,
                        on_value_change: move |text: String| on_type.call(text),
                    }
                }
            }
            ul { aria_label: "Sources", class: "flex flex-wrap gap-1.5",
                for article in sources {
                    li { key: "{article.id}", class: SOURCE,
                        BookOpenIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                        span { class: "min-w-0 truncate", "{article.title}" }
                    }
                }
            }
            if !is_editing {
                div { class: "flex flex-wrap items-center gap-2",
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        "data-send": "true",
                        state: send_state,
                        labels: send_labels(),
                        idle_icon: rsx! {
                            SendIcon {}
                        },
                        onclick: move |_| on_send.call(()),
                        class: send_class,
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        "data-edit": "true",
                        disabled: is_sending,
                        onclick: move |_| on_edit.call(()),
                        class: edit_class,
                        "Edit"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: is_sending,
                        onclick: move |_| on_regenerate.call(()),
                        class: regenerate_class,
                        RefreshCwIcon {}
                        "Regenerate"
                    }
                }
            }
            if is_editing {
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        disabled: is_empty,
                        focusable_when_disabled: true,
                        onclick: move |_| on_save.call(()),
                        class: save_class,
                        "Save draft"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| on_cancel.call(()),
                        "Cancel"
                    }
                }
            }
        }
    }
}

/// What is left once the reply is sent: reopen it, or go to the next
/// conversation that waits.
#[component]
fn Handled(has_next: bool, on_reopen: EventHandler<()>, on_next: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            p { class: "text-muted-foreground flex min-w-0 flex-1 items-center gap-1.5 text-xs",
                CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                "Handled. Your reply is in the thread"
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                "data-reopen": "true",
                onclick: move |_| on_reopen.call(()),
                class: "text-muted-foreground",
                UndoIcon {}
                "Reopen"
            }
            if has_next {
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    "data-next": "true",
                    onclick: move |_| on_next.call(()),
                    "Next conversation"
                    ArrowRightIcon {}
                }
            }
        }
    }
}

/// The conversation on one side of the thread, the reply on the other, and
/// under them what is left to do.
#[component]
pub fn ReadingPane(
    conversation: &'static Conversation,
    live: ConversationLive,
    is_streaming: bool,
    has_next: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_back: EventHandler<()>,
    on_send: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_type: EventHandler<String>,
    on_save: EventHandler<()>,
    on_cancel: EventHandler<()>,
    on_regenerate: EventHandler<()>,
    on_reopen: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = row_presence_of(should_reduce_motion());
    let is_handled = live.status == SendStatus::Handled;
    let has_sent = live.sent.is_some();
    let presence = use_presence(has_sent, row_presence);
    // The reply leaves with the words it showed.
    let mut kept_sent = use_hook(|| CopyValue::new(String::new()));
    if let Some(text) = &live.sent {
        kept_sent.set(text.clone());
    }
    let shown_sent = kept_sent.cloned();
    let is_back_pressed = pressed == Some("back");
    let back_class = cn(&[BACK, pressed_quiet_of(is_back_pressed)]);
    let byline = format!("{}, {}", conversation.customer, conversation.company);
    let received = format!("{} ago", conversation.received_ago);
    let topic_label = topic_label_of(conversation.topic);
    rsx! {
        section {
            aria_labelledby: labelled_by,
            class: "flex min-w-0 flex-1 flex-col gap-4",
            header { class: "flex items-start gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    "data-back": "true",
                    aria_label: "Back to the conversations",
                    onclick: move |_| on_back.call(()),
                    class: back_class,
                    ArrowLeftIcon {}
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    h2 {
                        id: heading_id,
                        "data-pane-heading": "true",
                        tabindex: "-1",
                        class: HEADING,
                        "{conversation.subject}"
                    }
                    p { class: "text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs",
                        CompanyMark {
                            seed: conversation.company,
                            size: CompanyMarkSize::Sm,
                        }
                        span { class: "truncate", "{byline}" }
                    }
                }
                Badge {
                    variant: topic_variant_of(conversation.topic),
                    class: "mt-1",
                    "{topic_label}"
                }
            }
            div { class: "flex flex-col",
                div { class: "flex items-end gap-2 pb-3",
                    Avatar { seed: conversation.customer, class: "size-7" }
                    div { class: "flex max-w-[85%] flex-col gap-1",
                        p { class: MESSAGE, "{conversation.message}" }
                        p { class: "text-muted-foreground ps-1 text-xs tabular-nums",
                            "{received}"
                        }
                    }
                }
                if presence.is_mounted() {
                    div {
                        class: "-mx-1 overflow-hidden px-1",
                        style: presence.style(),
                        "data-ndekoui-presence": presence.mark(),
                        onmounted: move |event| presence.on_mounted(event),
                        div { class: "flex items-end justify-end gap-2 pb-3",
                            p { class: SENT, "{shown_sent}" }
                            Avatar { seed: ME.name, class: "size-7" }
                        }
                    }
                }
            }
            AnimatedSize {
                if !is_handled {
                    DraftCard {
                        conversation,
                        live: live.clone(),
                        is_streaming,
                        pressed,
                        on_send,
                        on_edit,
                        on_type,
                        on_save,
                        on_cancel,
                        on_regenerate,
                    }
                }
                if is_handled {
                    Handled { has_next, on_reopen, on_next }
                }
            }
        }
    }
}
