pub mod conversation;
pub mod copilot_panel;
pub mod copilot_steps;
pub mod customer_card;
pub mod data;
pub mod draft_card;
pub mod refund_request;
pub mod reply_composer;
pub mod session;
pub mod ticket_list;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlTextAreaElement};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::conversation::{Conversation, ConversationHeader};
use self::copilot_panel::{CopilotPanel, CopilotWork};
use self::data::{SCRIPTED_TICKET, Ticket};
use self::refund_request::RefundRequest;
use self::reply_composer::ReplyComposer;
use self::session::{
    Decision, DraftStatus, InboxAction, InboxState, OpenTicket, REFUND_MS, RefundStatus, SEND_MS,
    SendStatus, TicketLive, live_of, open_of, placement_of, session,
};
use self::ticket_list::TicketList;

/// The width of the `@4xl` container variant: under it the ticket list
/// lives in a sheet.
const LIST_SHEET_BELOW_REM: f64 = 56.0;

/// The width of the `@2xl` container variant: under it the copilot lives in
/// a sheet.
const COPILOT_SHEET_BELOW_REM: f64 = 42.0;

const MAIN: &str = "bg-background @2xl:hairline-ring @2xl:ring-border flex min-w-0 flex-1 flex-col overflow-clip @2xl:rounded-xl @2xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const REPLY_AREA: &str = "mx-auto flex min-h-0 w-full max-w-2xl shrink flex-col gap-2 overflow-y-auto px-3 pt-1 pb-3 @2xl:px-4 @2xl:pb-4";

const REPLY_FIELD: &str = "[data-reply-field]";

fn ticket_of_open(open: &Option<OpenTicket>) -> Option<&'static Ticket> {
    let open = open.as_ref()?;
    Some(open.ticket)
}

fn is_scripted_open(state: &InboxState) -> bool {
    state.open_id == Some(SCRIPTED_TICKET)
}

/// The copilot follows one ticket: its work, its draft and its refund show
/// on that ticket only.
fn work_of(state: &InboxState) -> Option<CopilotWork> {
    if !is_scripted_open(state) {
        return None;
    }
    Some(CopilotWork {
        steps: state.steps.clone(),
        looked_up_fields: state.customer_fields,
        articles_found: state.articles_found,
        refund: state.refund,
    })
}

fn draft_of(state: &InboxState) -> DraftStatus {
    if !is_scripted_open(state) {
        return DraftStatus::None;
    }
    state.draft
}

fn refund_of(state: &InboxState) -> RefundStatus {
    if !is_scripted_open(state) {
        return RefundStatus::None;
    }
    state.refund
}

/// The ticket the reply box answers. The box only shows while a ticket is
/// open, so the first ticket is never more than a placeholder.
fn open_live_of(state: &InboxState) -> TicketLive {
    let id = state.open_id.unwrap_or_default();
    live_of(&state.live, id)
}

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || {
        let Some(target) = found_in(root, selector) else {
            return;
        };
        let _ = target.focus();
    });
}

/// Focuses the reply field with the caret after its last character, once
/// the page has drawn the change.
fn focus_reply_at_end(root: NodeRef<Div>) {
    request_animation_frame(move || {
        let Some(field) = found_in(root, REPLY_FIELD) else {
            return;
        };
        let Ok(field) = field.dyn_into::<HtmlTextAreaElement>() else {
            return;
        };
        let value = field.value();
        let end = value.encode_utf16().count() as u32;
        let _ = field.focus();
        let _ = field.set_selection_range(end, end);
    });
}

/// A help desk inbox with a copilot beside the conversation: it reads the
/// ticket, looks up the customer, finds the articles, drafts a reply a
/// person inserts, edits or discards, and asks before it refunds. Nothing
/// calls a network.
#[component]
pub fn Application11() -> impl IntoView {
    let config = session();
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let is_compact = use_is_narrow(node_ref, LIST_SHEET_BELOW_REM);
    let is_phone = use_is_narrow(node_ref, COPILOT_SHEET_BELOW_REM);
    let open = Memo::new(move |_| state.with(open_of));
    let open_id = Memo::new(move |_| state.with(|current| current.open_id));
    let has_open = Memo::new(move |_| {
        let id = open_id.get();
        id.is_some()
    });
    let live = Memo::new(move |_| state.with(|current| current.live.clone()));
    let open_live = Memo::new(move |_| state.with(open_live_of));
    let placement = Memo::new(move |_| state.with(placement_of));
    let work = Memo::new(move |_| state.with(work_of));
    let draft = Memo::new(move |_| state.with(draft_of));
    let refund = Memo::new(move |_| state.with(refund_of));
    let ticket = Memo::new(move |_| open.with(ticket_of_open));
    let shows_send_hint = Memo::new(move |_| state.with(|current| current.shows_send_hint));
    let empty_sends = Memo::new(move |_| state.with(|current| current.empty_sends));
    let is_insert_pressed = Signal::derive(move || pressed.get() == Some("insert"));
    let is_send_pressed = Signal::derive(move || pressed.get() == Some("send"));
    let is_list_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_list_open);
        is_compact.get() && is_open
    });
    let is_copilot_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_copilot_open);
        is_phone.get() && is_open
    });
    let is_behind_sheet = move || is_list_shown.get() || is_copilot_shown.get();
    let shows_refund_above_reply = Memo::new(move |_| {
        let has_refund = refund.get() != RefundStatus::None;
        is_phone.get() && has_refund
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });

    let open_ticket = Callback::new(move |id: &'static str| {
        // Read before the ticket opens: opening one closes the sheet.
        let was_list_shown = is_list_shown.get_untracked();
        act.run(InboxAction::Opened(id));
        if was_list_shown {
            focus_later(node_ref, "[data-sheet-open=\"list\"]");
        }
    });
    let send = Callback::new(move |()| {
        let Some(current) = open.get_untracked() else {
            return;
        };
        if current.live.send == SendStatus::Sending {
            return;
        }
        let id = current.id;
        let text = current.live.reply.trim();
        let is_empty = text.is_empty();
        act.run(InboxAction::SendPressed);
        if is_empty {
            return;
        }
        timeouts.schedule(move || act.run(InboxAction::Delivered(id)), SEND_MS);
    });
    // Insert leaves the reply ready to send as it is; Edit puts the caret at
    // its end.
    let insert = Callback::new(move |()| {
        act.run(InboxAction::DraftInserted);
        focus_later(node_ref, "[data-reply-send]");
    });
    let edit = Callback::new(move |()| {
        act.run(InboxAction::DraftInserted);
        focus_reply_at_end(node_ref);
    });
    let discard = Callback::new(move |()| {
        act.run(InboxAction::DraftDiscarded);
        focus_later(node_ref, "[data-draft-restore]");
    });
    let restore = Callback::new(move |()| {
        act.run(InboxAction::DraftRestored);
        focus_later(node_ref, REPLY_FIELD);
    });
    let type_reply = Callback::new(move |text: String| act.run(InboxAction::ReplyTyped(text)));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        act.run(InboxAction::RefundDecided(decision));
        focus_later(node_ref, "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || act.run(InboxAction::Refunded), REFUND_MS);
    });
    let open_list = Callback::new(move |()| {
        act.run(InboxAction::ListSheet(true));
        focus_later(node_ref, "[data-sheet-close=\"list\"]");
    });
    let close_list = Callback::new(move |()| {
        act.run(InboxAction::ListSheet(false));
        focus_later(node_ref, "[data-sheet-open=\"list\"]");
    });
    let open_copilot = Callback::new(move |()| {
        act.run(InboxAction::CopilotSheet(true));
        focus_later(node_ref, "[data-sheet-close=\"copilot\"]");
    });
    let close_copilot = Callback::new(move |()| {
        act.run(InboxAction::CopilotSheet(false));
        focus_later(node_ref, "[data-sheet-open=\"copilot\"]");
    });

    let ticket_list = move || {
        view! {
            <TicketList
                live=live
                open_id=open_id
                placement=placement
                pressed=pressed
                on_open=open_ticket
            />
        }
    };
    let wide_list = move || {
        let is_wide = !is_compact.get();
        is_wide.then(ticket_list)
    };
    let sheet_list = move || {
        let is_narrow = is_compact.get();
        is_narrow.then(ticket_list)
    };
    let wide_copilot = move || {
        let is_wide = !is_phone.get();
        is_wide.then(|| {
            view! {
                <CopilotPanel
                    ticket=ticket
                    work=work
                    shows_refund=true
                    pressed=pressed
                    on_decide=decide
                    class="w-full"
                />
            }
        })
    };
    let sheet_copilot = move || {
        let is_narrow = is_phone.get();
        is_narrow.then(|| {
            view! {
                <CopilotPanel
                    ticket=ticket
                    work=work
                    shows_refund=false
                    pressed=pressed
                    on_decide=decide
                    class="min-h-0 flex-1"
                />
            }
        })
    };
    let refund_above_reply = move || {
        let is_shown = shows_refund_above_reply.get();
        is_shown.then(|| {
            view! {
                <RefundRequest
                    status=refund
                    pressed=pressed
                    is_compact=true
                    on_decide=decide
                    class="shrink-0"
                />
            }
        })
    };
    let reply_area = move || {
        let is_shown = has_open.get();
        is_shown.then(|| {
            view! {
                <div class=REPLY_AREA>
                    {refund_above_reply}
                    <ReplyComposer
                        live=open_live
                        draft=draft
                        shows_send_hint=shows_send_hint
                        empty_sends=empty_sends
                        is_active=is_in_view
                        is_insert_pressed=is_insert_pressed
                        is_send_pressed=is_send_pressed
                        on_type=type_reply
                        on_send=send
                        on_insert=insert
                        on_edit=edit
                        on_discard=discard
                        on_restore=restore
                    />
                </div>
            }
        })
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-sidebar text-foreground @container min-h-dvh w-full"
            >
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=is_behind_sheet class="flex min-w-0 flex-1 gap-2 @2xl:p-2">
                        <aside aria-label="Tickets" class="hidden w-60 shrink-0 @4xl:flex">
                            {wide_list}
                        </aside>
                        <main class=MAIN>
                            <ConversationHeader
                                open=open
                                can_replay=can_replay
                                on_replay=session.restart
                                on_open_list=open_list
                                on_open_copilot=open_copilot
                            />
                            <Conversation open_id=open_id live=live refund=refund />
                            {reply_area}
                        </main>
                        <aside
                            aria-label="Copilot"
                            class="hidden w-72 shrink-0 py-1 @2xl:flex @4xl:w-80"
                        >
                            {wide_copilot}
                        </aside>
                    </div>
                    <InlineSheet
                        name="list"
                        label="Tickets"
                        close_label="Close the ticket list"
                        side=InlineSheetSide::Start
                        is_open=is_list_shown
                        class="@4xl:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=close_list
                    >
                        {sheet_list}
                    </InlineSheet>
                    <InlineSheet
                        name="copilot"
                        label="Copilot"
                        close_label="Close the copilot"
                        side=InlineSheetSide::Bottom
                        is_open=is_copilot_shown
                        class="@2xl:hidden"
                        panel_class="bg-sidebar h-[80%] gap-1 p-3"
                        on_close=close_copilot
                    >
                        {sheet_copilot}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
