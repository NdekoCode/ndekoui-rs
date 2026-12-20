use ndekoui_leptos::time::now_ms;

use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::agent_run::{CallStatus, Timespan};
use crate::components::lib::run_session::resting_of;

use super::data::{
    ARTICLES, CUSTOMER_FIELDS, EARLIER_REPLIES, EMPTY_SEND_HINT, REFUND, SCRIPTED_TICKET, StepId,
    TICKETS, Ticket, TicketStatus, draft_text, draft_tokens, ticket_of,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendStatus {
    Idle,
    Sending,
    Sent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftStatus {
    None,
    Streaming,
    Ready,
    Inserted,
    Discarded,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefundStatus {
    None,
    Asking,
    Issuing,
    Issued,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

/// Where a ticket stands in this session.
#[derive(Clone, Debug, PartialEq)]
pub struct TicketLive {
    pub id: &'static str,
    pub is_unread: bool,
    pub status: TicketStatus,
    pub reply: String,
    pub send: SendStatus,
    pub sent_replies: Vec<String>,
}

/// A step of the copilot: running, then done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepRun {
    pub id: StepId,
    pub status: CallStatus,
    pub started_at: f64,
    pub ended_at: Option<f64>,
}

impl StepRun {
    pub fn timespan(&self) -> Timespan {
        Timespan {
            started_at: Some(self.started_at),
            ended_at: self.ended_at,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct InboxState {
    pub open_id: Option<&'static str>,
    /// One entry per ticket, in the order of `TICKETS`.
    pub live: Vec<TicketLive>,
    pub steps: Vec<StepRun>,
    pub customer_fields: usize,
    pub articles_found: usize,
    pub draft: DraftStatus,
    pub refund: RefundStatus,
    pub empty_sends: u32,
    pub shows_send_hint: bool,
    pub spoken: String,
    pub is_list_open: bool,
    pub is_copilot_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum InboxAction {
    Opened(&'static str),
    StepStarted(StepId),
    StepDone(StepId),
    CustomerField,
    ArticleFound,
    DraftStarted,
    DraftReady,
    DraftInserted,
    DraftDiscarded,
    DraftRestored,
    ReplyTyped(String),
    SendPressed,
    Delivered(&'static str),
    RefundAsked,
    RefundDecided(Decision),
    Refunded,
    ListSheet(bool),
    CopilotSheet(bool),
    Batch(Vec<InboxAction>),
}

type Step = SessionStep<InboxState, InboxAction>;

/// The control the demonstration presses to open the scripted ticket.
pub const SCRIPTED_PRESS: &str = "ticket-torn-bag";

fn earlier_replies_of(id: &str) -> Vec<String> {
    let found = EARLIER_REPLIES.iter().find(|(ticket, _)| *ticket == id);
    let Some((_, reply)) = found else {
        return Vec::new();
    };
    vec![reply.to_string()]
}

fn live_of_ticket(ticket: &'static Ticket) -> TicketLive {
    TicketLive {
        id: ticket.id,
        is_unread: ticket.is_unread,
        status: ticket.status,
        reply: String::new(),
        send: SendStatus::Idle,
        sent_replies: earlier_replies_of(ticket.id),
    }
}

fn initial_live() -> Vec<TicketLive> {
    let lives = TICKETS.iter().map(live_of_ticket);
    lives.collect()
}

fn initial() -> InboxState {
    InboxState {
        open_id: None,
        live: initial_live(),
        steps: Vec::new(),
        customer_fields: 0,
        articles_found: 0,
        draft: DraftStatus::None,
        refund: RefundStatus::None,
        empty_sends: 0,
        shows_send_hint: false,
        spoken: String::new(),
        is_list_open: false,
        is_copilot_open: false,
    }
}

/// Where the ticket `id` stands.
pub fn live_of(live: &[TicketLive], id: &str) -> TicketLive {
    let found = live.iter().find(|entry| entry.id == id);
    let fallback = &live[0];
    found.unwrap_or(fallback).clone()
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenTicket {
    pub id: &'static str,
    pub ticket: &'static Ticket,
    pub live: TicketLive,
}

pub fn open_of(state: &InboxState) -> Option<OpenTicket> {
    let id = state.open_id?;
    let ticket = ticket_of(id);
    let live = live_of(&state.live, id);
    Some(OpenTicket { id, ticket, live })
}

fn status_name_of(status: TicketStatus) -> &'static str {
    match status {
        TicketStatus::Open => "open",
        TicketStatus::Pending => "pending",
        TicketStatus::Solved => "solved",
    }
}

/// Which group every ticket sits in. The rows of the list only measure
/// themselves again when it changes.
pub fn placement_of(state: &InboxState) -> String {
    let places = state.live.iter().map(|live| {
        let status = status_name_of(live.status);
        format!("{}:{status}", live.id)
    });
    let places: Vec<String> = places.collect();
    places.join(" ")
}

fn patched_live(
    state: &InboxState,
    id: &str,
    change: impl Fn(&TicketLive) -> TicketLive,
) -> InboxState {
    let live = state.live.iter().map(|entry| {
        if entry.id != id {
            return entry.clone();
        }
        change(entry)
    });
    InboxState {
        live: live.collect(),
        ..state.clone()
    }
}

fn opened(state: &InboxState, id: &'static str) -> InboxState {
    let ticket = ticket_of(id);
    let spoken = format!("{}, from {}", ticket.subject, ticket.customer.name);
    let read = patched_live(state, id, |live| TicketLive {
        is_unread: false,
        ..live.clone()
    });
    InboxState {
        open_id: Some(id),
        shows_send_hint: false,
        is_list_open: false,
        spoken,
        ..read
    }
}

fn step_started(state: &InboxState, id: StepId, now: f64) -> InboxState {
    let is_known = state.steps.iter().any(|run| run.id == id);
    if is_known {
        return state.clone();
    }
    let run = StepRun {
        id,
        status: CallStatus::Running,
        started_at: now,
        ended_at: None,
    };
    let mut steps = state.steps.clone();
    steps.push(run);
    InboxState {
        steps,
        ..state.clone()
    }
}

fn step_done(state: &InboxState, id: StepId, now: f64) -> InboxState {
    let steps = state.steps.iter().map(|run| {
        let is_running = run.status == CallStatus::Running;
        let is_target = run.id == id && is_running;
        if !is_target {
            return *run;
        }
        StepRun {
            status: CallStatus::Done,
            ended_at: Some(now),
            ..*run
        }
    });
    InboxState {
        steps: steps.collect(),
        ..state.clone()
    }
}

fn customer_field(state: &InboxState) -> InboxState {
    let filled = state.customer_fields + 1;
    let customer_fields = filled.min(CUSTOMER_FIELDS.len());
    InboxState {
        customer_fields,
        ..state.clone()
    }
}

fn article_found(state: &InboxState) -> InboxState {
    let found = state.articles_found + 1;
    let articles_found = found.min(ARTICLES.len());
    InboxState {
        articles_found,
        ..state.clone()
    }
}

fn draft_moved(state: &InboxState, from: DraftStatus, to: DraftStatus) -> InboxState {
    if state.draft != from {
        return state.clone();
    }
    InboxState {
        draft: to,
        ..state.clone()
    }
}

fn draft_ready(state: &InboxState) -> InboxState {
    if state.draft != DraftStatus::Streaming {
        return state.clone();
    }
    let sources = ARTICLES.len();
    let spoken = format!("The copilot drafted a reply with {sources} sources");
    InboxState {
        draft: DraftStatus::Ready,
        spoken,
        ..state.clone()
    }
}

/// Insert never throws away what a person already wrote: the draft goes
/// under it.
fn with_draft(reply: &str) -> String {
    let written = reply.trim();
    let draft = draft_text();
    if written.is_empty() {
        return draft;
    }
    format!("{written}\n\n{draft}")
}

fn draft_inserted(state: &InboxState) -> InboxState {
    if state.draft != DraftStatus::Ready {
        return state.clone();
    }
    let filled = patched_live(state, SCRIPTED_TICKET, |live| TicketLive {
        reply: with_draft(&live.reply),
        send: SendStatus::Idle,
        ..live.clone()
    });
    InboxState {
        draft: DraftStatus::Inserted,
        shows_send_hint: false,
        spoken: "Draft inserted in the reply box".to_string(),
        ..filled
    }
}

fn reply_typed(state: &InboxState, text: &str) -> InboxState {
    let Some(id) = state.open_id else {
        return state.clone();
    };
    let typed = patched_live(state, id, |live| TicketLive {
        reply: text.to_string(),
        send: SendStatus::Idle,
        ..live.clone()
    });
    InboxState {
        shows_send_hint: false,
        ..typed
    }
}

fn send_pressed(state: &InboxState) -> InboxState {
    let Some(id) = state.open_id else {
        return state.clone();
    };
    let live = live_of(&state.live, id);
    if live.send == SendStatus::Sending {
        return state.clone();
    }
    let is_empty = live.reply.trim().is_empty();
    if is_empty {
        let empty_sends = state.empty_sends + 1;
        return InboxState {
            empty_sends,
            shows_send_hint: true,
            spoken: EMPTY_SEND_HINT.to_string(),
            ..state.clone()
        };
    }
    let sending = patched_live(state, id, |current| TicketLive {
        send: SendStatus::Sending,
        ..current.clone()
    });
    InboxState {
        shows_send_hint: false,
        ..sending
    }
}

/// Once its ticket is answered, a draft has nothing left to offer: it
/// leaves the reply box, used or not.
fn draft_after_reply(state: &InboxState, id: &str) -> DraftStatus {
    let is_its_ticket = id == SCRIPTED_TICKET;
    let has_draft = state.draft != DraftStatus::None;
    if is_its_ticket && has_draft {
        return DraftStatus::Closed;
    }
    state.draft
}

fn delivered(state: &InboxState, id: &str) -> InboxState {
    let live = live_of(&state.live, id);
    if live.send != SendStatus::Sending {
        return state.clone();
    }
    let reply = live.reply.trim().to_string();
    let sent = patched_live(state, id, |current| {
        let mut sent_replies = current.sent_replies.clone();
        sent_replies.push(reply.clone());
        TicketLive {
            reply: String::new(),
            send: SendStatus::Sent,
            status: TicketStatus::Solved,
            sent_replies,
            ..current.clone()
        }
    });
    let draft = draft_after_reply(state, id);
    InboxState {
        draft,
        spoken: "Reply sent. The ticket is solved".to_string(),
        ..sent
    }
}

fn refund_asked(state: &InboxState) -> InboxState {
    if state.refund != RefundStatus::None {
        return state.clone();
    }
    let spoken = format!(
        "The copilot asks to refund {} to {}. Allow or deny it",
        REFUND.amount, REFUND.card
    );
    InboxState {
        refund: RefundStatus::Asking,
        spoken,
        ..state.clone()
    }
}

fn refund_decided(state: &InboxState, decision: Decision) -> InboxState {
    if state.refund != RefundStatus::Asking {
        return state.clone();
    }
    if decision == Decision::Approved {
        return InboxState {
            refund: RefundStatus::Issuing,
            ..state.clone()
        };
    }
    InboxState {
        refund: RefundStatus::Denied,
        spoken: "No refund was issued".to_string(),
        ..state.clone()
    }
}

fn refunded(state: &InboxState) -> InboxState {
    if state.refund != RefundStatus::Issuing {
        return state.clone();
    }
    let spoken = format!("Refund of {} issued to {}", REFUND.amount, REFUND.card);
    InboxState {
        refund: RefundStatus::Issued,
        spoken,
        ..state.clone()
    }
}

fn batched(state: &InboxState, actions: &[InboxAction], now: f64) -> InboxState {
    let mut next = state.clone();
    for inner in actions {
        next = apply_at(&next, inner, now);
    }
    next
}

fn apply_at(state: &InboxState, action: &InboxAction, now: f64) -> InboxState {
    match action {
        InboxAction::Opened(id) => opened(state, id),
        InboxAction::StepStarted(id) => step_started(state, *id, now),
        InboxAction::StepDone(id) => step_done(state, *id, now),
        InboxAction::CustomerField => customer_field(state),
        InboxAction::ArticleFound => article_found(state),
        InboxAction::DraftStarted => draft_moved(state, DraftStatus::None, DraftStatus::Streaming),
        InboxAction::DraftReady => draft_ready(state),
        InboxAction::DraftInserted => draft_inserted(state),
        InboxAction::DraftDiscarded => {
            draft_moved(state, DraftStatus::Ready, DraftStatus::Discarded)
        }
        InboxAction::DraftRestored => {
            draft_moved(state, DraftStatus::Discarded, DraftStatus::Ready)
        }
        InboxAction::ReplyTyped(text) => reply_typed(state, text),
        InboxAction::SendPressed => send_pressed(state),
        InboxAction::Delivered(id) => delivered(state, id),
        InboxAction::RefundAsked => refund_asked(state),
        InboxAction::RefundDecided(decision) => refund_decided(state, *decision),
        InboxAction::Refunded => refunded(state),
        InboxAction::ListSheet(is_open) => InboxState {
            is_list_open: *is_open,
            ..state.clone()
        },
        InboxAction::CopilotSheet(is_open) => InboxState {
            is_copilot_open: *is_open,
            ..state.clone()
        },
        InboxAction::Batch(actions) => batched(state, actions, now),
    }
}

fn reducer(state: &InboxState, action: &InboxAction) -> InboxState {
    let now = now_ms();
    apply_at(state, action, now)
}

fn has_opened_scripted(state: &InboxState) -> bool {
    let live = live_of(&state.live, SCRIPTED_TICKET);
    !live.is_unread
}

fn has_decided_refund(state: &InboxState) -> bool {
    state.refund != RefundStatus::Asking
}

fn has_handled_draft(state: &InboxState) -> bool {
    state.draft != DraftStatus::Ready
}

fn has_pressed_send(state: &InboxState) -> bool {
    let live = live_of(&state.live, SCRIPTED_TICKET);
    live.send != SendStatus::Idle
}

pub const DRAFT_WORD_MS: u32 = 45;

/// A stream is given a little longer than its words need, so its last word
/// lands before the next step.
const STREAM_MARGIN_MS: f64 = 200.0;

const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

pub const REFUND_MS: u64 = 900;

pub const SEND_MS: u64 = 1000;

const LOOP_AFTER_MS: f64 = 3600.0;

fn draft_ms() -> f64 {
    let words = draft_tokens().len() as f64;
    let stream_ms = words * f64::from(DRAFT_WORD_MS);
    stream_ms + STREAM_MARGIN_MS
}

fn frame(after: f64, actions: Vec<InboxAction>) -> Step {
    SessionStep::new(after, InboxAction::Batch(actions))
}

fn demo(after: f64, action: InboxAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// On a narrow page the list and the copilot live in sheets, which the
/// demonstration opens and closes as a person would.
fn opening() -> Vec<Step> {
    let open_scripted = SessionStep::new(900.0, InboxAction::Opened(SCRIPTED_TICKET))
        .by(StepBy::Person)
        .press(SCRIPTED_PRESS)
        .answered_when(has_opened_scripted);
    vec![
        demo(1200.0, InboxAction::ListSheet(true)),
        open_scripted,
        frame(600.0, vec![InboxAction::StepStarted(StepId::Read)]),
        demo(400.0, InboxAction::CopilotSheet(true)),
        frame(
            900.0,
            vec![
                InboxAction::StepDone(StepId::Read),
                InboxAction::StepStarted(StepId::Lookup),
            ],
        ),
        frame(600.0, vec![InboxAction::CustomerField]),
        frame(450.0, vec![InboxAction::CustomerField]),
        frame(
            450.0,
            vec![
                InboxAction::CustomerField,
                InboxAction::StepDone(StepId::Lookup),
                InboxAction::StepStarted(StepId::Search),
            ],
        ),
        frame(900.0, vec![InboxAction::ArticleFound]),
        frame(600.0, vec![InboxAction::ArticleFound]),
        frame(
            500.0,
            vec![
                InboxAction::StepDone(StepId::Search),
                InboxAction::StepStarted(StepId::Draft),
            ],
        ),
        demo(800.0, InboxAction::CopilotSheet(false)),
        frame(400.0, vec![InboxAction::DraftStarted]),
        frame(
            draft_ms(),
            vec![
                InboxAction::DraftReady,
                InboxAction::StepDone(StepId::Draft),
            ],
        ),
        frame(1100.0, vec![InboxAction::RefundAsked]),
    ]
}

fn closing() -> Vec<Step> {
    let allow = SessionStep::new(
        DEMO_DECIDES_AFTER_MS,
        InboxAction::RefundDecided(Decision::Approved),
    )
    .by(StepBy::Person)
    .press("allow")
    .answered_when(has_decided_refund);
    let insert = SessionStep::new(1400.0, InboxAction::DraftInserted)
        .by(StepBy::Person)
        .press("insert")
        .answered_when(has_handled_draft);
    let send = SessionStep::new(1500.0, InboxAction::SendPressed)
        .by(StepBy::Person)
        .press("send")
        .answered_when(has_pressed_send);
    vec![
        allow,
        SessionStep::new(REFUND_MS as f64, InboxAction::Refunded),
        insert,
        send,
        SessionStep::new(SEND_MS as f64, InboxAction::Delivered(SCRIPTED_TICKET)),
    ]
}

/// Under reduced motion the draft waits in the reply box with its sources
/// and the refund waits for an answer.
fn resting(opening: &[Step]) -> InboxState {
    let asked = resting_of(initial(), opening, apply_at);
    InboxState {
        is_list_open: false,
        is_copilot_open: false,
        spoken: String::new(),
        ..asked
    }
}

/// The inbox's session: the copilot works the torn bag, asks for a refund,
/// then the reply is inserted and sent.
pub fn session() -> SessionConfig<InboxState, InboxAction> {
    let opening = opening();
    let resting = resting(&opening);
    let mut script = opening;
    script.extend(closing());
    SessionConfig::new(reducer, initial(), resting, script, LOOP_AFTER_MS)
}
