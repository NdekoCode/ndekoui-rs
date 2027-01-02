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

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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

const LIST_SHEET_BELOW_REM: f64 = 56.0;

const COPILOT_SHEET_BELOW_REM: f64 = 42.0;

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(672.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn reply_area_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .min_h_0()
        .w_full()
        .max_w(rems(42.0))
        .flex_shrink_1()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .px_3()
        .pt_1()
        .pb_3()
        .at_container(px(672.0), |look| look.px_4().pb_4())
}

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

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

fn focus_reply_at_end() {
    page::caret_at_end_on("[data-reply-field]");
}

pub struct Application11 {
    key: Key,
}

component!(Application11);
ndekoui_gpui::default_new!(Application11);

#[allow(dead_code)]
impl Application11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = session();
        let session = use_session(window, cx, config);
        let timeouts = use_timeouts(window, cx);
        let compact = use_is_narrow(window, cx, LIST_SHEET_BELOW_REM);
        let phone = use_is_narrow(window, cx, COPILOT_SHEET_BELOW_REM);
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

        let open_ticket = {
            let is_list_shown = is_list_shown.clone();
            let session = session.clone();
            move |id: &'static str| {
                session.act(InboxAction::Opened(id));
                if is_list_shown {
                    focus_later("[data-sheet-open=\"list\"]");
                }
            }
        };
        let open_now = open.clone();
        let send = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |()| {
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
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(InboxAction::Delivered(id))
                    },
                    SEND_MS,
                );
            }
        };
        let insert = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::DraftInserted);
                focus_later("[data-reply-send]");
            }
        };
        let edit = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::DraftInserted);
                focus_reply_at_end();
            }
        };
        let discard = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::DraftDiscarded);
                focus_later("[data-draft-restore]");
            }
        };
        let restore = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::DraftRestored);
                focus_later("[data-reply-field]");
            }
        };
        let type_reply = {
            let session = session.clone();
            move |text: String| session.act(InboxAction::ReplyTyped(text))
        };
        let decide = {
            let session = session.clone();
            move |decision: Decision| {
                session.act(InboxAction::RefundDecided(decision));
                focus_later("[data-request]");
                if decision == Decision::Denied {
                    return;
                }
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(InboxAction::Refunded)
                    },
                    REFUND_MS,
                );
            }
        };
        let open_list = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::ListSheet(true));
                focus_later("[data-sheet-close=\"list\"]");
            }
        };
        let close_list = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::ListSheet(false));
                focus_later("[data-sheet-open=\"list\"]");
            }
        };
        let open_copilot = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::CopilotSheet(true));
                focus_later("[data-sheet-close=\"copilot\"]");
            }
        };
        let close_copilot = {
            let session = session.clone();
            move |()| {
                session.act(InboxAction::CopilotSheet(false));
                focus_later("[data-sheet-open=\"copilot\"]");
            }
        };

        ClockGate::new().is_active(is_in_view).child(
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().sidebar)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .h(vh(100.0))
                                .min_h(rems(40.0))
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_w_0()
                                        .flex_1()
                                        .gap_2()
                                        .at_container(px(672.0), |look| look.p_2()),
                                )
                                .inert(inert_of(is_behind_sheet).is_some())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .w(rems(15.0))
                                                .flex_shrink_0()
                                                .at_container(px(896.0), |look| look.flex()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Tickets")
                                        .when(!is_compact, |parent| {
                                            parent.child(
                                                TicketList::new(state.live.clone())
                                                    .open_id(state.open_id)
                                                    .placement(placement.clone())
                                                    .pressed(pressed)
                                                    .on_open(open_ticket),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(main_look())
                                        .role(Role::Main)
                                        .child(
                                            ConversationHeader::new()
                                                .open(open.clone())
                                                .can_replay(can_replay)
                                                .on_replay({
                                                    let session = session.clone();
                                                    move |()| session.restart()
                                                })
                                                .on_open_list(open_list)
                                                .on_open_copilot(open_copilot),
                                        )
                                        .children(
                                            Conversation::new(refund)
                                                .open(open.clone())
                                                .roots(window, cx),
                                        )
                                        .when_some(open.as_ref(), |parent, current| {
                                            parent.child(
                                                div()
                                                    .look(reply_area_look())
                                                    .when(shows_refund_above_reply, |parent| {
                                                        parent.child(
                                                            RefundRequest::new(refund)
                                                                .look(Look::new().flex_shrink_0())
                                                                .pressed(pressed)
                                                                .is_compact(true)
                                                                .on_decide(decide),
                                                        )
                                                    })
                                                    .child(
                                                        ReplyComposer::new(
                                                            current.live.clone(),
                                                            draft,
                                                        )
                                                        .shows_send_hint(state.shows_send_hint)
                                                        .empty_sends(state.empty_sends)
                                                        .is_active(is_in_view)
                                                        .is_insert_pressed(is_insert_pressed)
                                                        .is_send_pressed(is_send_pressed)
                                                        .on_type(type_reply)
                                                        .on_send(send)
                                                        .on_insert(insert)
                                                        .on_edit(edit)
                                                        .on_discard(discard)
                                                        .on_restore(restore),
                                                    ),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .w_72()
                                                .flex_shrink_0()
                                                .py_1()
                                                .at_container(px(672.0), |look| look.flex())
                                                .at_container(px(896.0), |look| look.w_80()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Copilot")
                                        .when(!is_phone, |parent| {
                                            parent.child(
                                                CopilotPanel::new()
                                                    .look(Look::new().w_full())
                                                    .ticket(ticket)
                                                    .work(work.clone())
                                                    .shows_refund(true)
                                                    .pressed(pressed)
                                                    .on_decide(decide),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                                .name("list")
                                .label("Tickets")
                                .close_label("Close the ticket list")
                                .side(InlineSheetSide::Start)
                                .is_open(is_list_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close(close_list)
                                .when(is_compact, |parent| {
                                    parent.child(
                                        TicketList::new(state.live.clone())
                                            .open_id(state.open_id)
                                            .placement(placement.clone())
                                            .pressed(pressed)
                                            .on_open(open_ticket),
                                    )
                                }),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(672.0), |look| look.hidden()))
                                .name("copilot")
                                .label("Copilot")
                                .close_label("Close the copilot")
                                .side(InlineSheetSide::Bottom)
                                .is_open(is_copilot_shown)
                                .panel_look(Look::new().bg(theme().sidebar).h_4_5().gap_1().p_3())
                                .on_close(close_copilot)
                                .when(is_phone, |parent| {
                                    parent.child(
                                        CopilotPanel::new()
                                            .look(Look::new().min_h_0().flex_1())
                                            .ticket(ticket)
                                            .work(work.clone())
                                            .shows_refund(false)
                                            .pressed(pressed)
                                            .on_decide(decide),
                                    )
                                }),
                        )
                        .child(LiveRegion::new().message(message))
                        .child(phone.probe()),
                )
                .child(session.probe())
                .child(compact.probe()),
        )
    }
}
