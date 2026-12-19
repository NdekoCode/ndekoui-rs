use std::collections::BTreeMap;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::{CONVERSATIONS, Conversation, conversation_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendStatus {
    Open,
    Sending,
    Handled,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConversationLive {
    pub status: SendStatus,
    /// Which of the agent's drafts shows.
    pub variant: usize,
    /// The draft as a person saved it, once they changed it.
    pub edited: Option<String>,
    /// What the editing field holds while the draft is being changed.
    pub editing: Option<String>,
    /// Counts the rewrites, so a rewritten draft arrives as a new text.
    pub rewrites: u32,
    /// The reply that was sent.
    pub sent: Option<String>,
}

/// Where each conversation stands, by its id.
pub type LiveById = BTreeMap<&'static str, ConversationLive>;

#[derive(Clone, Debug, PartialEq)]
pub struct InboxState {
    pub selected_id: &'static str,
    /// A narrow page shows the list or the conversation, never both.
    pub is_reading: bool,
    pub live: LiveById,
    /// The conversation whose draft is arriving word by word.
    pub streaming_id: Option<&'static str>,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InboxAction {
    Opened(&'static str),
    Closed,
    Regenerated(&'static str),
    EditStarted(&'static str),
    DraftTyped { id: &'static str, text: String },
    EditSaved(&'static str),
    EditCancelled(&'static str),
    SendPressed(&'static str),
    Delivered(&'static str),
    Reopened(&'static str),
}

type Step = SessionStep<InboxState, InboxAction>;

const FRESH: ConversationLive = ConversationLive {
    status: SendStatus::Open,
    variant: 0,
    edited: None,
    editing: None,
    rewrites: 0,
    sent: None,
};

fn initial_live_of() -> LiveById {
    let entries = CONVERSATIONS
        .iter()
        .map(|conversation| (conversation.id, FRESH));
    entries.collect()
}

const FIRST: &Conversation = &CONVERSATIONS[0];

const SECOND: &Conversation = &CONVERSATIONS[1];

pub fn initial() -> InboxState {
    InboxState {
        selected_id: FIRST.id,
        is_reading: false,
        live: initial_live_of(),
        streaming_id: None,
        spoken: String::new(),
    }
}

/// Where the conversation `id` stands: still untouched when the inbox
/// does not know it.
pub fn live_of(live: &LiveById, id: &str) -> ConversationLive {
    let found = live.get(id).cloned();
    found.unwrap_or(FRESH)
}

/// The reply as it would be sent: what a person saved, or the draft of the
/// agent.
pub fn draft_of(conversation: &Conversation, live: &ConversationLive) -> String {
    if let Some(edited) = &live.edited {
        return edited.clone();
    }
    let draft = conversation.drafts.get(live.variant).copied();
    let text = draft.unwrap_or_default();
    text.to_string()
}

fn has_status(state: &InboxState, id: &str, status: SendStatus) -> bool {
    let live = state.live.get(id);
    live.is_some_and(|found| found.status == status)
}

fn is_handled(state: &InboxState, conversation: &Conversation) -> bool {
    has_status(state, conversation.id, SendStatus::Handled)
}

pub fn handled_count_of(state: &InboxState) -> usize {
    let handled = CONVERSATIONS
        .iter()
        .filter(|conversation| is_handled(state, conversation));
    handled.count()
}

fn is_open(state: &InboxState, conversation: &Conversation) -> bool {
    has_status(state, conversation.id, SendStatus::Open)
}

/// The next conversation down the list that still waits for a reply,
/// starting again from the top.
pub fn next_open_after(state: &InboxState, id: &str) -> Option<&'static Conversation> {
    let index = CONVERSATIONS
        .iter()
        .position(|candidate| candidate.id == id);
    let after_start = index.map_or(0, |found| found + 1);
    let before_end = index.unwrap_or(0);
    let after = &CONVERSATIONS[after_start..];
    let before = &CONVERSATIONS[..before_end];
    let mut others = after.iter().chain(before);
    others.find(|candidate| is_open(state, candidate))
}

fn patched(state: &InboxState, id: &str, patch: impl FnOnce(&mut ConversationLive)) -> InboxState {
    let mut next = state.clone();
    if let Some(live) = next.live.get_mut(id) {
        patch(live);
    }
    next
}

fn is_known(state: &InboxState, id: &str) -> bool {
    state.live.contains_key(id)
}

fn opened(state: &InboxState, id: &'static str) -> InboxState {
    if !is_known(state, id) {
        return state.clone();
    }
    let conversation = conversation_of(id);
    let spoken = format!("{}: {}", conversation.customer, conversation.subject);
    InboxState {
        selected_id: id,
        is_reading: true,
        streaming_id: None,
        spoken,
        ..state.clone()
    }
}

/// A draft can be rewritten or sent while it is open and nobody is
/// changing it.
fn is_ready(live: Option<&ConversationLive>) -> bool {
    let Some(live) = live else {
        return false;
    };
    let is_open = live.status == SendStatus::Open;
    let is_being_edited = live.editing.is_some();
    is_open && !is_being_edited
}

fn regenerated(state: &InboxState, id: &'static str) -> InboxState {
    let live = state.live.get(id);
    if !is_ready(live) {
        return state.clone();
    }
    let conversation = conversation_of(id);
    let draft_count = conversation.drafts.len();
    let next = patched(state, id, |live| {
        let following = live.variant + 1;
        live.variant = following % draft_count;
        live.edited = None;
        live.rewrites += 1;
    });
    InboxState {
        streaming_id: Some(id),
        spoken: String::from("Draft rewritten"),
        ..next
    }
}

fn edit_started(state: &InboxState, id: &str) -> InboxState {
    let Some(live) = state.live.get(id) else {
        return state.clone();
    };
    if !is_ready(Some(live)) {
        return state.clone();
    }
    let conversation = conversation_of(id);
    let editing = draft_of(conversation, live);
    let next = patched(state, id, |live| live.editing = Some(editing));
    InboxState {
        streaming_id: None,
        ..next
    }
}

fn is_editing(state: &InboxState, id: &str) -> bool {
    let live = state.live.get(id);
    live.is_some_and(|found| found.editing.is_some())
}

fn draft_typed(state: &InboxState, id: &str, text: &str) -> InboxState {
    if !is_editing(state, id) {
        return state.clone();
    }
    patched(state, id, |live| live.editing = Some(text.to_string()))
}

/// An empty reply cannot be saved: the button that saves it is off while
/// the field is empty.
fn edit_saved(state: &InboxState, id: &str) -> InboxState {
    let live = state.live.get(id);
    let editing = live.and_then(|found| found.editing.as_deref());
    let Some(editing) = editing else {
        return state.clone();
    };
    let text = editing.trim();
    if text.is_empty() {
        return state.clone();
    }
    let saved = text.to_string();
    let next = patched(state, id, |live| {
        live.edited = Some(saved);
        live.editing = None;
    });
    InboxState {
        spoken: String::from("Draft saved"),
        ..next
    }
}

fn edit_cancelled(state: &InboxState, id: &str) -> InboxState {
    if !is_editing(state, id) {
        return state.clone();
    }
    patched(state, id, |live| live.editing = None)
}

fn send_pressed(state: &InboxState, id: &str) -> InboxState {
    if !is_ready(state.live.get(id)) {
        return state.clone();
    }
    let next = patched(state, id, |live| live.status = SendStatus::Sending);
    InboxState {
        streaming_id: None,
        ..next
    }
}

fn delivered(state: &InboxState, id: &str) -> InboxState {
    let Some(live) = state.live.get(id) else {
        return state.clone();
    };
    if live.status != SendStatus::Sending {
        return state.clone();
    }
    let conversation = conversation_of(id);
    let sent = draft_of(conversation, live);
    let next = patched(state, id, |live| {
        live.status = SendStatus::Handled;
        live.sent = Some(sent);
    });
    let handled = handled_count_of(&next);
    let total = CONVERSATIONS.len();
    let spoken = format!(
        "Reply sent to {}. {handled} of {total} handled",
        conversation.customer
    );
    InboxState { spoken, ..next }
}

fn reopened(state: &InboxState, id: &str) -> InboxState {
    if !has_status(state, id, SendStatus::Handled) {
        return state.clone();
    }
    let next = patched(state, id, |live| {
        live.status = SendStatus::Open;
        live.sent = None;
    });
    InboxState {
        spoken: String::from("Conversation reopened"),
        ..next
    }
}

pub fn reducer(state: &InboxState, action: &InboxAction) -> InboxState {
    match action {
        InboxAction::Opened(id) => opened(state, id),
        InboxAction::Closed => InboxState {
            is_reading: false,
            ..state.clone()
        },
        InboxAction::Regenerated(id) => regenerated(state, id),
        InboxAction::EditStarted(id) => edit_started(state, id),
        InboxAction::DraftTyped { id, text } => draft_typed(state, id, text),
        InboxAction::EditSaved(id) => edit_saved(state, id),
        InboxAction::EditCancelled(id) => edit_cancelled(state, id),
        InboxAction::SendPressed(id) => send_pressed(state, id),
        InboxAction::Delivered(id) => delivered(state, id),
        InboxAction::Reopened(id) => reopened(state, id),
    }
}

/// How long a reply takes to leave.
pub const SEND_MS: u64 = 900;

const KEY_MS: u64 = 40;

/// What the demonstration adds to the second draft before it saves it.
const ADDED_SENTENCE: &str = " Thank you for flagging it so quickly.";

fn typing_step(index: usize, typed: &str, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS) as f64;
    let second_draft = SECOND.drafts[0];
    let text = format!("{second_draft}{typed}");
    let action = InboxAction::DraftTyped {
        id: SECOND.id,
        text,
    };
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn typing_steps(start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(ADDED_SENTENCE);
    let numbered = prefixes.iter().enumerate();
    let steps = numbered.map(|(index, typed)| typing_step(index, typed, start_after));
    steps.collect()
}

fn demo_step(after: f64, press: &'static str, action: InboxAction) -> Step {
    let step = SessionStep::new(after, action).by(StepBy::Demo);
    step.press(press)
}

/// The first draft is rewritten and sent, then the list comes back.
fn first_reply() -> Vec<Step> {
    let delivered = SessionStep::new(SEND_MS as f64, InboxAction::Delivered(FIRST.id));
    vec![
        demo_step(1500.0, "row-locked-out", InboxAction::Opened(FIRST.id)),
        demo_step(1900.0, "regenerate", InboxAction::Regenerated(FIRST.id)),
        demo_step(3400.0, "send", InboxAction::SendPressed(FIRST.id)),
        delivered,
        demo_step(1700.0, "back", InboxAction::Closed),
    ]
}

/// The second draft is opened, changed and saved.
fn second_edit() -> Vec<Step> {
    let opening = vec![
        demo_step(1400.0, "row-double-charge", InboxAction::Opened(SECOND.id)),
        demo_step(1700.0, "edit", InboxAction::EditStarted(SECOND.id)),
    ];
    let saving = vec![demo_step(800.0, "save", InboxAction::EditSaved(SECOND.id))];
    [opening, typing_steps(900), saving].concat()
}

/// The inbox is already sorted and drafted, so a person does everything
/// from here and every step is the demonstration's, except the reply that
/// leaves on its own once Send is pressed. The first draft is rewritten and
/// sent, then the second one is edited and saved.
pub fn script() -> Vec<Step> {
    [first_reply(), second_edit()].concat()
}

/// Under reduced motion the inbox rests where the script ends: the first
/// conversation is handled in its place, and the second one is open with
/// the draft a person just changed.
pub fn resting() -> InboxState {
    let mut state = initial();
    for step in script() {
        state = reducer(&state, &step.action);
    }
    InboxState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 4200.0;
