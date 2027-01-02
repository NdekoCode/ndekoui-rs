pub mod app_sidebar;
pub mod approval_card;
pub mod chat_header;
pub mod cited_answer;
pub mod composer;
pub mod data;
pub mod model_picker;
pub mod run_details;
pub mod session;
pub mod thinking_block;
pub mod thread;
pub mod work_line;

use gpui::{Rems, Role};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_sidebar::{AppSidebar, rows_of};
use self::chat_header::ChatHeader;
use self::composer::Composer;
use self::data::{
    BRAND_NAME, DECLINED_LINE, LIVE_ID, LIVE_TITLE, ModelId, NEW_CHAT_TITLE, NEW_ID, SOURCES,
    STOPPED_LINE, chat_of,
};
use self::run_details::RunDetails;
use self::session::{
    ChatAction, ChatState, Decision, Stage, is_busy, is_over, is_read_only, sendable_text_of,
    session,
};
use self::thread::Thread;

const SIDEBAR_SHEET_BELOW_REM: f64 = 48.0;

const DETAILS_SHEET_BELOW_REM: f64 = 72.0;

const SIDEBAR_WIDTH: Rems = rems(16.0);

const PANEL_WIDTH: Rems = rems(21.0);

fn grid_look() -> Look {
    Look::new()
        .grid()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .grid_cols(1)
        .transition(Moves::SIZE, 300, Curve::Drawer)
        .at_container(px(768.0), |look| {
            look.grid_columns(&[Track::Var("sidebar-w"), Track::Fr(1.0)])
                .p_2()
        })
        .at_container(px(1152.0), |look| {
            look.grid_columns(&[
                Track::Var("sidebar-w"),
                Track::Fr(1.0),
                Track::Var("panel-w"),
            ])
        })
}

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_h_0()
        .min_w_0()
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

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_full()
        .min_h_0()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn width_of(is_shown: bool, width: Rems) -> Rems {
    if is_shown {
        return width;
    }
    rems(0.0)
}

fn layout_style_of(is_sidebar_shown: bool, is_panel_shown: bool) -> Look {
    let sidebar_width = width_of(is_sidebar_shown, SIDEBAR_WIDTH);
    let panel_width = width_of(is_panel_shown, PANEL_WIDTH);
    Look::new()
        .var("sidebar-w", sidebar_width)
        .var("panel-w", panel_width)
}

fn title_of(state: &ChatState) -> &'static str {
    if state.active_id == LIVE_ID {
        if state.question.is_none() {
            return NEW_CHAT_TITLE;
        }
        return LIVE_TITLE;
    }
    if state.active_id == NEW_ID {
        return NEW_CHAT_TITLE;
    }
    chat_of(state.active_id).title
}

fn placeholder_of(state: &ChatState) -> &'static str {
    if is_read_only(state) {
        return "Start a new chat to write";
    }
    if state.active_id == NEW_ID {
        return "Message Quenby";
    }
    let stage = state.stage;
    if stage == Stage::Idle {
        return "Ask about a shipment";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask a follow-up";
    }
    "Quenby is working"
}

fn announcement_of(state: &ChatState) -> String {
    match state.stage {
        Stage::Thinking => String::from("Quenby is thinking"),
        Stage::Asking => {
            String::from("Quenby asks to read the forwarder rate sheet. Allow or deny it")
        }
        Stage::Answering => String::from("Quenby is writing the answer"),
        Stage::Done => {
            let sources = count_of(SOURCES.len(), "source", None);
            format!("The answer is ready, with {sources}")
        }
        Stage::Declined => String::from(DECLINED_LINE),
        Stage::Stopped => String::from(STOPPED_LINE),
        Stage::Idle | Stage::Working => String::new(),
    }
}

fn empty_line_of(state: &ChatState) -> &'static str {
    if state.active_id == LIVE_ID {
        return "The plan, the tool calls and the cost of the run show here once you ask a question.";
    }
    "Nothing runs in this chat. The details of a run show here when the assistant works."
}

fn has_run_in(state: &ChatState) -> bool {
    let is_live_chat = state.active_id == LIVE_ID;
    let has_asked = state.question.is_some();
    is_live_chat && has_asked
}

fn shows_stop_in(state: &ChatState) -> bool {
    let is_live_chat = state.active_id == LIVE_ID;
    is_live_chat && is_busy(state.stage)
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct Application08 {
    key: Key,
}

component!(Application08);
ndekoui_gpui::default_new!(Application08);

#[allow(dead_code)]
impl Application08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let sidebar_box = use_is_narrow(window, cx, SIDEBAR_SHEET_BELOW_REM);
        let details_box = use_is_narrow(window, cx, DETAILS_SHEET_BELOW_REM);
        let state = session.state();
        let has_sidebar_sheet = sidebar_box.is_narrow();
        let has_details_sheet = details_box.is_narrow();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let stage = state.stage;
        let has_run = has_run_in(&state);
        let can_send = sendable_text_of(&state).is_some();
        let shows_stop = shows_stop_in(&state);
        let read_only = is_read_only(&state);
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_sidebar_sheet_shown = has_sidebar_sheet && state.is_sidebar_sheet_open;
        let is_details_sheet_shown = has_details_sheet && state.is_details_sheet_open;
        let is_behind_sheet = is_sidebar_sheet_shown || is_details_sheet_shown;
        let is_sidebar_shown = !state.is_sidebar_collapsed;
        let is_panel_shown = state.is_panel_open && !has_details_sheet;
        let can_show_details = has_details_sheet || !is_panel_shown;
        let announcement = announcement_of(&state);
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let layout_style = layout_style_of(is_sidebar_shown, is_panel_shown);
        let is_collapsed = state.is_sidebar_collapsed;
        let is_panel_open = state.is_panel_open;
        let rows = rows_of(&state);
        let pressed = session.pressed();
        let is_send_pressed = pressed == Some("send");
        let sheet_label = format!("{BRAND_NAME} chats");

        let send = {
            let can_send = can_send.clone();
            let session = session.clone();
            move |_: ()| {
                if !can_send {
                    return;
                }
                session.act(ChatAction::Sent);
            }
        };
        let stop = {
            let session = session.clone();
            move |_: ()| session.act(ChatAction::Stopped)
        };
        let decide = {
            let session = session.clone();
            move |decision: Decision| {
                session.act(ChatAction::Decided(decision));
                focus_later("[data-request]");
            }
        };
        let toggle_sidebar = {
            let has_sidebar_sheet = has_sidebar_sheet.clone();
            let is_collapsed = is_collapsed.clone();
            let session = session.clone();
            move |_: ()| {
                if has_sidebar_sheet {
                    session.act(ChatAction::SidebarSheet(true));
                    focus_later("[data-sheet-close=\"chats\"]");
                    return;
                }
                session.act(ChatAction::SidebarCollapsed(!is_collapsed));
            }
        };
        let close_sidebar_sheet = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChatAction::SidebarSheet(false));
                focus_later("[data-sidebar-toggle]");
            }
        };
        let open_details_sheet = {
            let session = session.clone();
            move || {
                session.act(ChatAction::DetailsSheet(true));
                focus_later("[data-sheet-close=\"details\"]");
            }
        };
        let close_details_sheet = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChatAction::DetailsSheet(false));
                focus_later("[data-details-toggle]");
            }
        };
        let toggle_details = {
            let has_details_sheet = has_details_sheet.clone();
            let is_panel_open = is_panel_open.clone();
            let open_details_sheet = open_details_sheet.clone();
            let session = session.clone();
            move |_: ()| {
                if has_details_sheet {
                    open_details_sheet();
                    return;
                }
                session.act(ChatAction::Panel(!is_panel_open));
            }
        };
        let show_details = {
            let has_details_sheet = has_details_sheet.clone();
            let session = session.clone();
            move |_: ()| {
                if has_details_sheet {
                    open_details_sheet();
                    return;
                }
                session.act(ChatAction::Panel(true));
            }
        };
        let open_chat = {
            let session = session.clone();
            move |id: &'static str| {
                session.act(ChatAction::ChatOpened(id));
                focus_later("[data-composer-field]");
            }
        };
        let start_new_chat = {
            let session = session.clone();
            move |_: ()| {
                session.act(ChatAction::NewChat);
                focus_later("[data-composer-field]");
            }
        };
        let suggest = {
            let session = session.clone();
            move |text: &'static str| {
                session.act(ChatAction::Typed(text.to_string()));
                focus_later("[data-composer-field]");
            }
        };
        let change_search = {
            let session = session.clone();
            move |text: String| session.act(ChatAction::Searched(text))
        };
        let change_model = {
            let session = session.clone();
            move |next: ModelId| session.act(ChatAction::ModelSet(next))
        };
        let change_draft = {
            let session = session.clone();
            move |text: String| session.act(ChatAction::Typed(text))
        };
        let sidebar_of = || {
            AppSidebar::new(rows.clone())
                .active_id(state.active_id)
                .search(state.search.clone())
                .on_search(change_search)
                .on_open(open_chat)
                .on_new_chat(start_new_chat)
                .into_any_element()
        };
        let wide_sidebar = sidebar_of();
        let sheet_sidebar = sidebar_of();
        let details_of = |look: Look| {
            RunDetails::new(
                stage,
                state.plan.clone(),
                state.calls.clone(),
                state.tokens,
                state.run_model,
            )
            .look(look)
            .cost_usd(state.cost_usd)
            .has_run(has_run)
            .empty_line(empty_line_of(&state))
            .into_any_element()
        };
        let wide_details = details_of(Look::new().w_full());
        let sheet_details = details_of(Look::new().flex_1());

        ClockGate::new().is_active(is_in_view).child(
            div()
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
                                .look(cn([layout_style, grid_look()]))
                                .inert(inert_of(is_behind_sheet).is_some())
                                .child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .min_h_0()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .at_container(px(768.0), |look| look.block()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Chats")
                                        .inert(inert_of(is_collapsed).is_some())
                                        .child(
                                            div()
                                                .look(Look::new().h_full().w_64().pr_2())
                                                .when(!has_sidebar_sheet, |parent| {
                                                    parent.child(wide_sidebar)
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(main_look())
                                        .role(Role::Main)
                                        .child(
                                            ChatHeader::new(stage, state.model)
                                                .title(title_of(&state))
                                                .has_sidebar_sheet(has_sidebar_sheet)
                                                .has_details_sheet(has_details_sheet)
                                                .is_sidebar_shown(is_sidebar_shown)
                                                .is_details_shown(is_panel_shown)
                                                .can_replay(can_replay)
                                                .on_toggle_sidebar(toggle_sidebar)
                                                .on_toggle_details(toggle_details)
                                                .on_model_change(change_model)
                                                .on_replay({
                                                    let session = session.clone();
                                                    move |_| session.restart()
                                                }),
                                        )
                                        .child(
                                            Thread::new(state.clone())
                                                .when_some(pressed, |parent, pressed| {
                                                    parent.pressed(pressed)
                                                })
                                                .is_active(is_in_view)
                                                .on_decide(decide)
                                                .can_show_details(can_show_details)
                                                .on_show_details(show_details)
                                                .on_suggest(suggest),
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
                                                .child(
                                                    Composer::new()
                                                        .draft(state.draft.clone())
                                                        .placeholder(placeholder_of(&state))
                                                        .can_send(can_send)
                                                        .is_running(shows_stop)
                                                        .is_read_only(read_only)
                                                        .is_send_pressed(is_send_pressed)
                                                        .on_draft_change(change_draft)
                                                        .on_send(send)
                                                        .on_stop(stop),
                                                ),
                                        ),
                                )
                                .child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .hidden()
                                                .min_h_0()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .at_container(px(1152.0), |look| look.block()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Run details")
                                        .inert(inert_of(!is_panel_open).is_some())
                                        .child(
                                            div()
                                                .look(Look::new().h_full().w(rems(21.0)).pl_2())
                                                .child(
                                                    div()
                                                        .look(panel_look())
                                                        .when(!has_details_sheet, |parent| {
                                                            parent.child(wide_details)
                                                        }),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("chats")
                                .label(sheet_label)
                                .close_label("Close the chats")
                                .side(InlineSheetSide::Start)
                                .is_open(is_sidebar_sheet_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close(close_sidebar_sheet)
                                .when(has_sidebar_sheet, |parent| parent.child(sheet_sidebar)),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(1152.0), |look| look.hidden()))
                                .name("details")
                                .label("Run details")
                                .close_label("Close the run details")
                                .side(InlineSheetSide::Bottom)
                                .closer(InlineSheetCloser::Grip)
                                .is_open(is_details_sheet_shown)
                                .panel_look(Look::new().h_4_5().px_4().pb_4())
                                .on_close(close_details_sheet)
                                .when(has_details_sheet, |parent| parent.child(sheet_details)),
                        )
                        .child(LiveRegion::new().message(message))
                        .child(details_box.probe()),
                )
                .child(session.probe())
                .child(sidebar_box.probe()),
        )
    }
}
