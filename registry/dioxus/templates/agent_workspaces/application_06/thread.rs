use dioxus::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};

use super::agent_turn::{AgentTurn, OperatorTile};
use super::chips::AttachmentChip;
use super::data::{
    FOLLOW_UP_REPLY, LIVE_ID, NEW_ID, effort_word_of, past_session_of, skill_of, tool_of,
};
use super::session::{Decision, Turn, WorkspaceState};

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

/// A message the person sent, as its bubble.
#[component]
fn PersonBubble(text: String) -> Element {
    rsx! {
        p { class: PERSON_BUBBLE, "{text}" }
    }
}

fn settings_line_of(turn: &Turn) -> String {
    let effort = effort_word_of(turn.effort);
    let mut parts = vec![format!("{effort} effort")];
    for id in &turn.tool_ids {
        let tool = tool_of(*id);
        parts.push(tool.name.to_string());
    }
    for id in &turn.skill_ids {
        let skill = skill_of(*id);
        parts.push(skill.name.to_string());
    }
    parts.join(", ")
}

/// What the person sent: the files, the text and the settings it ran with.
#[component]
fn PersonMessage(turn: Turn) -> Element {
    let has_files = !turn.attachments.is_empty();
    let settings = settings_line_of(&turn);

    rsx! {
        div { class: "flex max-w-[85%] flex-col items-end gap-1.5 self-end",
            if has_files {
                ul {
                    "aria-label": "Sent with this message",
                    class: "flex flex-wrap justify-end gap-1.5",
                    for attachment in turn.attachments.iter().cloned() {
                        AttachmentChip { key: "{attachment.id}", attachment }
                    }
                }
            }
            p { class: "bg-foreground/[0.06] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed",
                "{turn.text}"
            }
            p { class: "text-muted-foreground text-end text-xs", "{settings}" }
        }
    }
}

/// A line written in a new session, and the operator's fixed reply.
#[component]
fn CannedReply(text: String) -> Element {
    rsx! {
        PersonBubble { text }
        div { class: "flex items-start gap-2.5",
            OperatorTile {}
            p { class: "text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed",
                "{FOLLOW_UP_REPLY}"
            }
        }
    }
}

/// What an empty session says before the first message.
#[component]
fn EmptySession() -> Element {
    rsx! {
        div { class: "m-auto flex w-full max-w-sm flex-col items-center gap-1.5 py-6 text-center",
            h2 { class: "text-base font-semibold text-balance", "Describe the work" }
            p { class: "text-muted-foreground text-[13px] leading-relaxed text-balance",
                "Attach a photo or a file, switch on the tools it may use and set how hard it thinks. Each step shows here as it happens."
            }
        }
    }
}

/// An earlier session, as its prompt and a summary of what came of it.
#[component]
fn PastSummary(id: &'static str) -> Element {
    let session = past_session_of(id);

    rsx! {
        PersonBubble { text: session.prompt.to_string() }
        div { class: "flex items-start gap-2.5",
            OperatorTile {}
            div { class: "flex min-w-0 flex-1 flex-col gap-2 pt-1",
                p { class: "text-sm leading-relaxed", "{session.summary}" }
                p { class: "text-muted-foreground text-xs",
                    "A summary of an earlier session. It cannot be continued here."
                }
            }
        }
    }
}

/// A turn: the person's message, then the operator's side.
#[component]
fn TurnView(
    turn: Turn,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
    rsx! {
        PersonMessage { turn: turn.clone() }
        AgentTurn {
            turn,
            pressed,
            is_active,
            on_decide,
        }
    }
}

/// The open session: the live run, a new session's lines, or an earlier
/// session's summary. It follows its last line while the person has not
/// scrolled away.
#[component]
pub fn Thread(
    state: WorkspaceState,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let active_id = state.active_id;
    let is_live = active_id == LIVE_ID;
    let is_new = active_id == NEW_ID;
    let is_other = !is_live;
    let is_past = is_other && !is_new;
    let has_turns = !state.turns.is_empty();
    let has_new_lines = !state.new_lines.is_empty();
    let shows_live_empty = is_live && !has_turns;
    let shows_new_empty = is_new && !has_new_lines;
    let new_lines = state.new_lines.iter().cloned().enumerate();

    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-0 flex-1 overflow-y-auto",
            div {
                onresize: move |_| follow.follow(),
                class: "mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5",
                if shows_live_empty {
                    EmptySession {}
                }
                if is_live {
                    for turn in state.turns.iter().cloned() {
                        TurnView {
                            key: "{turn.id}",
                            turn,
                            pressed,
                            is_active,
                            on_decide,
                        }
                    }
                }
                if shows_new_empty {
                    EmptySession {}
                }
                if is_new {
                    for (index, text) in new_lines {
                        CannedReply { key: "{index}", text }
                    }
                }
                if is_past {
                    PastSummary { id: active_id }
                }
            }
        }
    }
}
