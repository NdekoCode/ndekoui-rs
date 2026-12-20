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

use dioxus::prelude::*;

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
    SendStatus, open_of, placement_of, session,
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

/// Focuses what a selector finds in the block, once the page has drawn the
/// change. It takes the block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Focuses the reply field with the caret after its last character, once
/// the page has drawn the change. It takes the block's autoplay mark.
const FOCUS_REPLY_END: &str = r#"
const mark = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const field = root?.querySelector("[data-reply-field]");
  if (!field) {
    return;
  }
  const end = field.value.length;
  field.focus();
  field.setSelectionRange(end, end);
});
"#;

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so a page that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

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

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn focus_reply_at_end(mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_REPLY_END);
    let _ = script.send(mark);
}

/// A help desk inbox with a copilot beside the conversation: it reads the
/// ticket, looks up the customer, finds the articles, drafts a reply a
/// person inserts, edits or discards, and asks before it refunds. Nothing
/// calls a network.
#[component]
pub fn Application11() -> Element {
    let config = session();
    let session = use_session(config);
    let timeouts = use_timeouts();
    // One element carries one measure, and the inner shell is as wide as
    // the block: the list measures the block, the copilot the shell.
    let compact = use_is_narrow(LIST_SHEET_BELOW_REM);
    let phone = use_is_narrow(COPILOT_SHEET_BELOW_REM);
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let is_compact = compact.is_narrow();
    let is_phone = phone.is_narrow();
    let open = open_of(&state);
    let work = work_of(&state);
    let draft = draft_of(&state);
    let refund = refund_of(&state);
    let ticket = ticket_of_open(&open);
    let placement = placement_of(&state);
    let is_list_shown = is_compact && state.is_list_open;
    let is_copilot_shown = is_phone && state.is_copilot_open;
    let is_behind_sheet = is_list_shown || is_copilot_shown;
    let has_refund = refund != RefundStatus::None;
    let shows_refund_above_reply = is_phone && has_refund;
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let said = spoken_unless(is_autoplaying, &state.spoken);
    let message = said.to_string();
    let is_insert_pressed = pressed == Some("insert");
    let is_send_pressed = pressed == Some("send");
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        compact.on_mounted(event);
    };

    let open_ticket = move |id: &'static str| {
        session.act(InboxAction::Opened(id));
        if is_list_shown {
            focus_later(session.mark(), "[data-sheet-open=\"list\"]");
        }
    };
    let open_now = open.clone();
    let send = move |()| {
        let Some(current) = &open_now else {
            return;
        };
        if current.live.send == SendStatus::Sending {
            return;
        }
        let id = current.id;
        let text = current.live.reply.trim();
        let is_empty = text.is_empty();
        session.act(InboxAction::SendPressed);
        if is_empty {
            return;
        }
        timeouts.schedule(move || session.act(InboxAction::Delivered(id)), SEND_MS);
    };
    // Insert leaves the reply ready to send as it is; Edit puts the caret at
    // its end.
    let insert = move |()| {
        session.act(InboxAction::DraftInserted);
        focus_later(session.mark(), "[data-reply-send]");
    };
    let edit = move |()| {
        session.act(InboxAction::DraftInserted);
        focus_reply_at_end(session.mark());
    };
    let discard = move |()| {
        session.act(InboxAction::DraftDiscarded);
        focus_later(session.mark(), "[data-draft-restore]");
    };
    let restore = move |()| {
        session.act(InboxAction::DraftRestored);
        focus_later(session.mark(), "[data-reply-field]");
    };
    let type_reply = move |text: String| session.act(InboxAction::ReplyTyped(text));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: Decision| {
        session.act(InboxAction::RefundDecided(decision));
        focus_later(session.mark(), "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || session.act(InboxAction::Refunded), REFUND_MS);
    };
    let open_list = move |()| {
        session.act(InboxAction::ListSheet(true));
        focus_later(session.mark(), "[data-sheet-close=\"list\"]");
    };
    let close_list = move |()| {
        session.act(InboxAction::ListSheet(false));
        focus_later(session.mark(), "[data-sheet-open=\"list\"]");
    };
    let open_copilot = move |()| {
        session.act(InboxAction::CopilotSheet(true));
        focus_later(session.mark(), "[data-sheet-close=\"copilot\"]");
    };
    let close_copilot = move |()| {
        session.act(InboxAction::CopilotSheet(false));
        focus_later(session.mark(), "[data-sheet-open=\"copilot\"]");
    };

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": compact.mark(),
                onmounted: mount,
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div {
                    "data-ndekoui-narrow": phone.mark(),
                    onmounted: move |event| phone.on_mounted(event),
                    class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: inert_of(is_behind_sheet),
                        class: "flex min-w-0 flex-1 gap-2 @2xl:p-2",
                        aside {
                            "aria-label": "Tickets",
                            class: "hidden w-60 shrink-0 @4xl:flex",
                            if !is_compact {
                                TicketList {
                                    live: state.live.clone(),
                                    open_id: state.open_id,
                                    placement: placement.clone(),
                                    pressed,
                                    on_open: open_ticket,
                                }
                            }
                        }
                        main { class: MAIN,
                            ConversationHeader {
                                open: open.clone(),
                                can_replay,
                                on_replay: move |()| session.restart(),
                                on_open_list: open_list,
                                on_open_copilot: open_copilot,
                            }
                            Conversation { open: open.clone(), refund }
                            if let Some(current) = &open {
                                div { class: REPLY_AREA,
                                    if shows_refund_above_reply {
                                        RefundRequest {
                                            status: refund,
                                            pressed,
                                            is_compact: true,
                                            on_decide: decide,
                                            class: "shrink-0",
                                        }
                                    }
                                    ReplyComposer {
                                        live: current.live.clone(),
                                        draft,
                                        shows_send_hint: state.shows_send_hint,
                                        empty_sends: state.empty_sends,
                                        is_active: is_in_view,
                                        is_insert_pressed,
                                        is_send_pressed,
                                        on_type: type_reply,
                                        on_send: send,
                                        on_insert: insert,
                                        on_edit: edit,
                                        on_discard: discard,
                                        on_restore: restore,
                                    }
                                }
                            }
                        }
                        aside {
                            "aria-label": "Copilot",
                            class: "hidden w-72 shrink-0 py-1 @2xl:flex @4xl:w-80",
                            if !is_phone {
                                CopilotPanel {
                                    ticket,
                                    work: work.clone(),
                                    shows_refund: true,
                                    pressed,
                                    on_decide: decide,
                                    class: "w-full",
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "list",
                        label: "Tickets",
                        close_label: "Close the ticket list",
                        side: InlineSheetSide::Start,
                        is_open: is_list_shown,
                        class: "@4xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_list,
                        if is_compact {
                            TicketList {
                                live: state.live.clone(),
                                open_id: state.open_id,
                                placement: placement.clone(),
                                pressed,
                                on_open: open_ticket,
                            }
                        }
                    }
                    InlineSheet {
                        name: "copilot",
                        label: "Copilot",
                        close_label: "Close the copilot",
                        side: InlineSheetSide::Bottom,
                        is_open: is_copilot_shown,
                        class: "@2xl:hidden",
                        panel_class: "bg-sidebar h-[80%] gap-1 p-3",
                        on_close: close_copilot,
                        if is_phone {
                            CopilotPanel {
                                ticket,
                                work: work.clone(),
                                shows_refund: false,
                                pressed,
                                on_decide: decide,
                                class: "min-h-0 flex-1",
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
