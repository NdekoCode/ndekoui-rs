use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, MousePointerIcon, XIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::{format_cost, series_color_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{AgentId, COMMENT, ChangeId, DocAgent, Paragraph, Segment, agent_of, change_of};
use super::session::{
    ChangeStatus, CommentStatus, Decision, DocState, Pointer, TYPE_TICK_MS, change_status_of,
};

const INSERT_CLASS: &str = "rounded-[3px] underline decoration-2 underline-offset-[3px]";

const ACCEPTED: &str =
    "bg-success/0 starting:bg-success/25 rounded-[3px] transition-colors duration-1000 ease-out";

const DECISION_TRAY: &str = "bg-card hairline-ring ring-foreground/15 dark:bg-foreground/[0.08] ms-1.5 inline-flex items-center gap-0.5 rounded-lg p-0.5 align-middle shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-opacity duration-300 starting:opacity-0";

const DECISION_BUTTON: &str = "focus-visible:ring-ring/40 inline-flex size-5 cursor-pointer items-center justify-center rounded-md outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97]";

const POINTER: &str = "pointer-events-none absolute top-0 left-0 z-10 flex items-start transition-[translate,opacity] duration-700 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// The key of the comment among the margin's layers.
const COMMENT_KEY: &str = "comment";

fn gem_style_of(agent: &DocAgent) -> String {
    let color = series_color_of(agent.series);
    format!("--gem:{color}")
}

/// The inserted words carry the author's colour as a line and a tint; the
/// text itself stays the text colour.
fn insert_style_of(agent: &DocAgent) -> String {
    let color = series_color_of(agent.series);
    format!(
        "text-decoration-color:{color};background-color:color-mix(in oklab, {color} 14%, transparent)"
    )
}

/// An agent's tile, in its series colour.
#[component]
pub fn AgentTile(agent: &'static DocAgent) -> Element {
    let color = series_color_of(agent.series);

    rsx! {
        MeshTile { seed: agent.name, color, class: "size-6 rounded-md" }
    }
}

fn typed_of(text: &str, count: usize) -> String {
    let typed = text.chars().take(count);
    typed.collect()
}

/// Only these words re-render while a suggestion types itself.
#[component]
fn TypedInsert(text: &'static str, agent: &'static DocAgent, is_active: bool) -> Element {
    let count = use_revealed_count(text.len(), is_active, TYPE_TICK_MS, 1);
    let typed = typed_of(text, count);

    rsx! {
        ins { style: insert_style_of(agent), class: INSERT_CLASS,
            "{typed}"
            span {
                "aria-hidden": "true",
                class: "bg-foreground/60 ms-px inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]",
            }
        }
    }
}

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-90 bg-success/25";
    }
    ""
}

/// Whether the demonstration presses the accept of the change `id`.
fn is_accept_of(pressed: Option<&'static str>, id: ChangeId) -> bool {
    let Some(control) = pressed else {
        return false;
    };
    control.strip_prefix("accept-") == Some(id.key())
}

/// What every tracked change shares: where each one stands, the pressed
/// control, whether the block plays, and the person's decisions.
#[derive(Clone, PartialEq)]
pub struct ChangeHandlers {
    pub state: DocState,
    pub pressed: Option<&'static str>,
    pub is_active: bool,
    pub on_decide: EventHandler<(ChangeId, Decision)>,
}

fn is_original_of(status: ChangeStatus) -> bool {
    let is_hidden = status == ChangeStatus::Hidden;
    let is_rejected = status == ChangeStatus::Rejected;
    is_hidden || is_rejected
}

/// A suggestion in the text: what it strikes out, what it types, and its
/// decision once made.
#[component]
fn TrackedChangeView(id: ChangeId, handlers: ChangeHandlers) -> Element {
    let change = change_of(id);
    let agent = agent_of(change.author);
    let status = change_status_of(&handlers.state, id);
    if is_original_of(status) {
        return rsx! {
            span { "{change.removed}" }
        };
    }
    if status == ChangeStatus::Accepted {
        return rsx! {
            span { class: ACCEPTED, "{change.inserted}" }
        };
    }
    let has_removal = !change.removed.is_empty();
    let is_typing = status == ChangeStatus::Typing;
    let is_pending = status == ChangeStatus::Pending;
    let is_pressed = is_accept_of(handlers.pressed, id);
    let accept_class = cn(&[
        DECISION_BUTTON,
        "text-success-foreground hover:bg-success/15",
        pressed_of(is_pressed),
    ]);
    let reject_class = cn(&[
        DECISION_BUTTON,
        "text-destructive-ink hover:bg-destructive/10",
    ]);
    let on_decide = handlers.on_decide;

    rsx! {
        span {
            if has_removal {
                del { class: "text-muted-foreground decoration-foreground/40", "{change.removed}" }
            }
            if has_removal {
                " "
            }
            if is_typing {
                TypedInsert {
                    text: change.inserted,
                    agent,
                    is_active: handlers.is_active,
                }
            }
            if is_pending {
                ins { style: insert_style_of(agent), class: INSERT_CLASS, "{change.inserted}" }
                span { class: DECISION_TRAY,
                    button {
                        r#type: "button",
                        "aria-label": "Accept the suggestion by {agent.name}: {change.summary}",
                        onclick: move |_| on_decide.call((id, Decision::Accepted)),
                        class: accept_class,
                        CheckIcon { class: "size-3.5" }
                    }
                    button {
                        r#type: "button",
                        "aria-label": "Reject the suggestion by {agent.name}: {change.summary}",
                        onclick: move |_| on_decide.call((id, Decision::Rejected)),
                        class: reject_class,
                        XIcon { class: "size-3.5" }
                    }
                }
            }
        }
    }
}

/// A run of plain text, or a tracked change.
#[component]
fn SegmentView(segment: Segment, handlers: ChangeHandlers) -> Element {
    match segment {
        Segment::Text(text) => rsx! {
            span { "{text}" }
        },
        Segment::Change(id) => rsx! {
            TrackedChangeView { id, handlers }
        },
    }
}

/// Three dots while the reviewer writes its comment.
#[component]
fn TypingDots(name: &'static str) -> Element {
    rsx! {
        span { class: "flex h-5 items-center gap-1", role: "status",
            span { class: "sr-only", "{name} is writing a comment" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:160ms]" }
            span { class: "bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:320ms]" }
        }
    }
}

/// The reviewer's comment in the margin, folding in as it is written and
/// out once resolved.
#[component]
fn CommentCard(
    status: CommentStatus,
    presence: PresenceRow,
    on_resolve: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let agent = agent_of(COMMENT.author);
    let is_typing = status == CommentStatus::Typing;
    let is_posted = status == CommentStatus::Posted;

    rsx! {
        aside {
            "aria-label": "Comment by {agent.name}",
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "bg-foreground/[0.04] mt-2 flex flex-col gap-1.5 rounded-lg p-2.5 @3xl:mt-0",
                div { class: "flex items-center gap-2",
                    AgentTile { agent }
                    span { class: "text-xs font-medium", "{agent.name}" }
                }
                if is_typing {
                    TypingDots { name: agent.name }
                }
                if is_posted {
                    p { class: "text-[13px] leading-snug transition-opacity duration-300 starting:opacity-0",
                        "{COMMENT.text}"
                    }
                }
                if is_posted {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_resolve.call(()),
                        class: "text-muted-foreground -ms-1.5 w-fit",
                        "Resolve"
                    }
                }
            }
        }
    }
}

fn comment_items_of(status: CommentStatus) -> Vec<CommentStatus> {
    let is_typing = status == CommentStatus::Typing;
    let is_posted = status == CommentStatus::Posted;
    let is_shown = is_typing || is_posted;
    if !is_shown {
        return Vec::new();
    }
    vec![status]
}

/// The comment in the margin while it is written or open.
#[component]
fn MarginComment(status: CommentStatus, on_resolve: EventHandler<()>) -> Element {
    let items = comment_items_of(status);
    let list = use_presence_list(&items, |_: &CommentStatus| COMMENT_KEY, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        for row in rows {
            CommentCard {
                key: "{row.key}",
                status: row.item,
                presence: row.presence,
                on_resolve,
            }
        }
    }
}

/// A paragraph of the brief, with the reviewer's comment beside the one it
/// is about.
#[component]
pub fn ParagraphRow(
    paragraph: &'static Paragraph,
    comment: CommentStatus,
    on_resolve_comment: EventHandler<()>,
    handlers: ChangeHandlers,
) -> Element {
    let has_comment = COMMENT.paragraph == paragraph.id;
    let segments = paragraph.segments.iter().enumerate();

    rsx! {
        div { class: "grid gap-x-6 @3xl:grid-cols-[minmax(0,1fr)_14rem]",
            div { class: "flex flex-col gap-1",
                h3 { class: "text-sm font-semibold", "{paragraph.heading}" }
                p {
                    "data-paragraph": paragraph.id.key(),
                    class: "text-sm leading-7",
                    for (index, segment) in segments {
                        SegmentView {
                            key: "{index}",
                            segment: *segment,
                            handlers: handlers.clone(),
                        }
                    }
                }
            }
            div {
                if has_comment {
                    MarginComment { status: comment, on_resolve: on_resolve_comment }
                }
            }
        }
    }
}

fn idle_tone_of(is_idle: bool) -> &'static str {
    if is_idle {
        return "opacity-0";
    }
    "opacity-100"
}

/// The pointer glides with a transition on its position and fades once
/// its agent has nothing to do.
#[component]
pub fn AgentPointer(agent: &'static DocAgent, pointer: Pointer) -> Element {
    let is_idle = pointer.target.is_none();
    let color = series_color_of(agent.series);
    let classes = cn(&[POINTER, idle_tone_of(is_idle)]);
    let cost = format_cost(pointer.spend_usd);

    rsx! {
        span {
            "data-pointer": agent.id.key(),
            "aria-hidden": "true",
            class: classes,
            MousePointerIcon { class: "size-4 fill-current", style: "color:{color}" }
            span {
                style: gem_style_of(agent),
                class: "gem-plate mt-3 flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap",
                "{agent.name}"
                span { class: "opacity-80", "{pointer.action}" }
                span { class: "tabular-nums", "{cost}" }
            }
        }
    }
}

/// Where along its paragraph each agent rests, so two pointers on one
/// paragraph do not cover each other.
pub fn reach_of(agent: AgentId) -> f64 {
    match agent {
        AgentId::Writer => 0.42,
        AgentId::Reviewer => 0.12,
    }
}
