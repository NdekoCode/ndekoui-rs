pub mod agent_turn;
pub mod approval_card;
pub mod call_row;
pub mod chips;
pub mod composer;
pub mod data;
pub mod effort_ramp;
pub mod queue_tray;
pub mod result_cards;
pub mod session;
pub mod session_header;
pub mod sessions_sidebar;
pub mod thinking_row;
pub mod thread;
pub mod tools_menu;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::composer::{Composer, ReadOnlyNote};
use self::data::{
    Attachment, BRAND, DECLINED_LINE, Effort, LIVE_ID, LIVE_TITLE, NEW_ID, NEW_SESSION_TITLE,
    SkillId, ToolId, UNPAID_TOTAL, past_session_of,
};
use self::session::{
    Decision, TurnStage, WorkspaceAction, WorkspaceState, is_busy, is_read_only, sendable_text_of,
    session,
};
use self::session_header::{SessionHeader, status_word_of};
use self::sessions_sidebar::{SessionsSidebar, rows_of};
use self::thread::Thread;

const SHEET_BELOW_REM: f64 = 48.0;

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn title_of(state: &WorkspaceState) -> &'static str {
    if state.active_id == LIVE_ID {
        if state.turns.is_empty() {
            return NEW_SESSION_TITLE;
        }
        return LIVE_TITLE;
    }
    if state.active_id == NEW_ID {
        return NEW_SESSION_TITLE;
    }
    let session = past_session_of(state.active_id);
    session.title
}

fn placeholder_of(state: &WorkspaceState) -> &'static str {
    let Some(last) = state.turns.last() else {
        return "Describe the work";
    };
    if state.active_id == NEW_ID {
        return "Describe the work";
    }
    if last.stage == TurnStage::Asking {
        return "Allow or deny the request above, or queue a follow-up";
    }
    if is_busy(state) {
        return "Write a follow-up. It waits until the agent is done";
    }
    "Ask for something else"
}

fn announcement_of(state: &WorkspaceState) -> String {
    let Some(last) = state.turns.last() else {
        return String::new();
    };
    match last.stage {
        TurnStage::Asking => {
            format!(
                "Operator asks to send {} reminders on WhatsApp. Allow or deny it",
                UNPAID_TOTAL.count
            )
        }
        TurnStage::Declined => DECLINED_LINE.to_string(),
        TurnStage::Done => "Operator is done".to_string(),
        TurnStage::Thinking | TurnStage::Working | TurnStage::Answering => String::new(),
    }
}

fn last_stage_of(state: &WorkspaceState) -> Option<TurnStage> {
    let last = state.turns.last()?;
    Some(last.stage)
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub struct Application06 {
    key: Key,
}

component!(Application06);
ndekoui_gpui::default_new!(Application06);

#[allow(dead_code)]
impl Application06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = session();
        let session = use_session(window, cx, config);
        let narrow = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let has_sheet = narrow.is_narrow();
        let has_wide_sidebar = !has_sheet;
        let sendable = sendable_text_of(&state);
        let can_send = sendable.is_some();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let is_sheet_shown = has_sheet && state.is_sidebar_open;
        let is_read_only_now = is_read_only(&state);
        let is_busy_now = is_busy(&state);
        let announcement = announcement_of(&state);
        let said = spoken_unless(is_autoplaying, &announcement);
        let message = said.to_string();
        let last = state.turns.last();
        let status_word = status_word_of(last);
        let rows = rows_of(&state);
        let sheet_label = format!("{} sessions", BRAND.name);
        let send = {
            let can_send = can_send.clone();
            let session = session.clone();
            move |()| {
                if !can_send {
                    return;
                }
                session.act(WorkspaceAction::Sent);
            }
        };
        let decide = {
            let session = session.clone();
            move |decision: Decision| {
                session.act(WorkspaceAction::Decided(decision));
                focus_later("[data-request]");
            }
        };
        let open_sessions = {
            let session = session.clone();
            move |()| {
                session.act(WorkspaceAction::Sidebar(true));
                focus_later("[data-sheet-close=\"sessions\"]");
            }
        };
        let close_sessions = {
            let session = session.clone();
            move |()| {
                session.act(WorkspaceAction::Sidebar(false));
                focus_later("[data-sidebar-open]");
            }
        };
        let open_session = {
            let session = session.clone();
            move |id: &'static str| {
                session.act(WorkspaceAction::SessionOpened(id));
                focus_later("[data-composer-field]");
            }
        };
        let start_new_session = {
            let session = session.clone();
            move |()| {
                session.act(WorkspaceAction::NewSession);
                focus_later("[data-composer-field]");
            }
        };
        let search_sessions = {
            let session = session.clone();
            move |text: String| session.act(WorkspaceAction::Searched(text))
        };
        let type_draft = {
            let session = session.clone();
            move |text: String| session.act(WorkspaceAction::Typed(text))
        };
        let attach = {
            let session = session.clone();
            move |picked: Vec<Attachment>| session.act(WorkspaceAction::Attached(picked))
        };
        let detach = {
            let session = session.clone();
            move |id: String| session.act(WorkspaceAction::Detached(id))
        };
        let toggle_tool = {
            let session = session.clone();
            move |id: ToolId| session.act(WorkspaceAction::ToolToggled(id))
        };
        let toggle_skill = {
            let session = session.clone();
            move |id: SkillId| session.act(WorkspaceAction::SkillToggled(id))
        };
        let set_effort = {
            let session = session.clone();
            move |value: Effort| session.act(WorkspaceAction::EffortSet(value))
        };
        let remove_queued = {
            let session = session.clone();
            move |id: usize| session.act(WorkspaceAction::QueueRemoved(id))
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
                                        .at_container(px(768.0), |look| look.p_2()),
                                )
                                .inert(inert_of(is_sheet_shown).is_some())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .w_64()
                                                .flex_shrink_0()
                                                .pr_2()
                                                .at_container(px(768.0), |look| look.flex()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Sessions")
                                        .when(has_wide_sidebar, |parent| {
                                            parent.child(
                                                SessionsSidebar::new(rows.clone())
                                                    .active_id(state.active_id)
                                                    .search(state.search.clone())
                                                    .on_search(search_sessions)
                                                    .on_open(open_session)
                                                    .on_new_session(start_new_session),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .look(main_look())
                                        .role(Role::Main)
                                        .child(
                                            SessionHeader::new()
                                                .title(title_of(&state))
                                                .stage(last_stage_of(&state))
                                                .status_word(status_word)
                                                .cost_usd(state.cost_usd)
                                                .has_sheet(has_sheet)
                                                .can_replay(can_replay)
                                                .on_replay({
                                                    let session = session.clone();
                                                    move |()| session.restart()
                                                })
                                                .on_open_sessions(open_sessions),
                                        )
                                        .child(
                                            Thread::new(state.clone())
                                                .pressed(pressed)
                                                .is_active(is_in_view)
                                                .on_decide(decide),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .mx_auto()
                                                        .w_full()
                                                        .max_w(rems(42.0))
                                                        .flex_shrink_0()
                                                        .px_4()
                                                        .pb_4(),
                                                )
                                                .map(|parent| {
                                                    if is_read_only_now {
                                                        return parent.child(
                                                            ReadOnlyNote::new()
                                                                .on_new_session(start_new_session),
                                                        );
                                                    }
                                                    parent.child(
                                                        Composer::new(
                                                            state.attachments.clone(),
                                                            state.tool_ids.clone(),
                                                            state.skill_ids.clone(),
                                                            state.queue.clone(),
                                                            state.hint,
                                                        )
                                                        .draft(state.draft.clone())
                                                        .placeholder(placeholder_of(&state))
                                                        .can_send(can_send)
                                                        .is_busy(is_busy_now)
                                                        .effort(state.effort)
                                                        .refusals(state.refusals)
                                                        .pressed(pressed)
                                                        .on_draft_change(type_draft)
                                                        .on_send(send)
                                                        .on_attach(attach)
                                                        .on_detach(detach)
                                                        .on_toggle_tool(toggle_tool)
                                                        .on_toggle_skill(toggle_skill)
                                                        .on_effort_change(set_effort)
                                                        .on_remove_queued(remove_queued),
                                                    )
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("sessions")
                                .label(sheet_label)
                                .close_label("Close the sessions")
                                .side(InlineSheetSide::Start)
                                .is_open(is_sheet_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close(close_sessions)
                                .when(has_sheet, |parent| {
                                    parent.child(
                                        SessionsSidebar::new(rows)
                                            .active_id(state.active_id)
                                            .search(state.search.clone())
                                            .on_search(search_sessions)
                                            .on_open(open_session)
                                            .on_new_session(start_new_session),
                                    )
                                }),
                        )
                        .child(LiveRegion::new().message(message)),
                )
                .child(session.probe())
                .child(narrow.probe()),
        )
    }
}
