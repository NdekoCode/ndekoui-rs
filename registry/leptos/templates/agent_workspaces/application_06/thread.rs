use leptos::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};

use super::agent_turn::{AgentTurn, OperatorTile};
use super::chips::AttachmentChip;
use super::data::{
    Attachment, FOLLOW_UP_REPLY, LIVE_ID, NEW_ID, effort_word_of, past_session_of, skill_of,
    tool_of,
};
use super::session::{Decision, Turn, WorkspaceState};

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

/// A message the person sent, as its bubble.
#[component]
fn PersonBubble(text: String) -> impl IntoView {
    view! { <p class=PERSON_BUBBLE>{text}</p> }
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

fn files_of(attachments: Vec<Attachment>) -> Option<impl IntoView + use<>> {
    if attachments.is_empty() {
        return None;
    }
    let chips = attachments.into_iter().map(|attachment| {
        view! { <AttachmentChip attachment=attachment /> }
    });
    let chips = chips.collect_view();
    let files = view! {
        <ul aria-label="Sent with this message" class="flex flex-wrap justify-end gap-1.5">
            {chips}
        </ul>
    };
    Some(files)
}

/// What the person sent: the files, the text and the settings it ran with.
#[component]
fn PersonMessage(turn: Turn) -> impl IntoView {
    let settings = settings_line_of(&turn);
    let files = files_of(turn.attachments);

    view! {
        <div class="flex max-w-[85%] flex-col items-end gap-1.5 self-end">
            {files}
            <p class="bg-foreground/[0.06] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed">
                {turn.text}
            </p>
            <p class="text-muted-foreground text-end text-xs">{settings}</p>
        </div>
    }
}

/// A line written in a new session, and the operator's fixed reply.
#[component]
fn CannedReply(text: String) -> impl IntoView {
    view! {
        <PersonBubble text=text />
        <div class="flex items-start gap-2.5">
            <OperatorTile />
            <p class="text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed">
                {FOLLOW_UP_REPLY}
            </p>
        </div>
    }
}

/// What an empty session says before the first message.
#[component]
fn EmptySession() -> impl IntoView {
    view! {
        <div class="m-auto flex w-full max-w-sm flex-col items-center gap-1.5 py-6 text-center">
            <h2 class="text-base font-semibold text-balance">"Describe the work"</h2>
            <p class="text-muted-foreground text-[13px] leading-relaxed text-balance">
                "Attach a photo or a file, switch on the tools it may use and set how hard it thinks. Each step shows here as it happens."
            </p>
        </div>
    }
}

/// An earlier session, as its prompt and a summary of what came of it.
#[component]
fn PastSummary(id: &'static str) -> impl IntoView {
    let session = past_session_of(id);

    view! {
        <PersonBubble text=session.prompt.to_string() />
        <div class="flex items-start gap-2.5">
            <OperatorTile />
            <div class="flex min-w-0 flex-1 flex-col gap-2 pt-1">
                <p class="text-sm leading-relaxed">{session.summary}</p>
                <p class="text-muted-foreground text-xs">
                    "A summary of an earlier session. It cannot be continued here."
                </p>
            </div>
        </div>
    }
}

/// A turn: the person's message, then the operator's side.
#[component]
fn TurnView(
    turn: Signal<Turn>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    view! {
        <PersonMessage turn=turn.get_untracked() />
        <AgentTurn turn=turn pressed=pressed is_active=is_active on_decide=on_decide />
    }
}

fn turn_in(turns: &[Turn], id: usize) -> Option<Turn> {
    let found = turns.iter().find(|turn| turn.id == id);
    found.cloned()
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn past_of(active_id: &'static str, is_past: bool) -> Option<impl IntoView + use<>> {
    if !is_past {
        return None;
    }
    Some(view! { <PastSummary id=active_id /> })
}

/// The open session: the live run, a new session's lines, or an earlier
/// session's summary. It follows its last line while the person has not
/// scrolled away.
#[component]
pub fn Thread(
    #[prop(into)] state: Signal<WorkspaceState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let active_id = Memo::new(move |_| state.with(|current| current.active_id));
    let is_live = Memo::new(move |_| active_id.get() == LIVE_ID);
    let is_new = Memo::new(move |_| active_id.get() == NEW_ID);
    let is_past = Memo::new(move |_| {
        let is_other = !is_live.get();
        is_other && !is_new.get()
    });
    let has_turns = Memo::new(move |_| state.with(|current| !current.turns.is_empty()));
    let has_new_lines = Memo::new(move |_| state.with(|current| !current.new_lines.is_empty()));
    let shows_live_empty = move || {
        let is_empty = !has_turns.get();
        is_live.get() && is_empty
    };
    let shows_new_empty = move || {
        let is_empty = !has_new_lines.get();
        is_new.get() && is_empty
    };
    let turns = move || {
        let shown = is_live.get();
        if !shown {
            return Vec::new();
        }
        state.with(|current| current.turns.clone())
    };
    let new_lines = move || {
        let shown = is_new.get();
        if !shown {
            return Vec::new();
        }
        state.with(|current| numbered(&current.new_lines))
    };
    let turn_view_of = move |first: Turn| {
        let id = first.id;
        let turn = Memo::new(move |_| {
            let found = state.with(|current| turn_in(&current.turns, id));
            found.unwrap_or_else(|| first.clone())
        });
        let turn = Signal::from(turn);
        view! { <TurnView turn=turn pressed=pressed is_active=is_active on_decide=on_decide /> }
    };
    let past = move || past_of(active_id.get(), is_past.get());

    view! {
        <div
            node_ref=follow.scroller
            on:scroll=move |_| follow.update_pinned()
            class="min-h-0 flex-1 overflow-y-auto"
        >
            <div
                node_ref=follow.content.node()
                class="mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5"
            >
                <Show when=shows_live_empty>
                    <EmptySession />
                </Show>
                <For each=turns key=|turn| turn.id children=turn_view_of />
                <Show when=shows_new_empty>
                    <EmptySession />
                </Show>
                <For each=new_lines key=|(index, _)| *index let:entry>
                    <CannedReply text=entry.1 />
                </For>
                {past}
            </div>
        </div>
    }
}
