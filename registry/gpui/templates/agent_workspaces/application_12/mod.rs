pub mod app_header;
pub mod composer;
pub mod data;
pub mod diff_view;
pub mod preview_view;
pub mod pull_request;
pub mod session;
pub mod status_footer;
pub mod tests_view;
pub mod thread;
pub mod work_panel;
pub mod work_steps;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_header::AppHeader;
use self::composer::Composer;
use self::data::{DECLINED_LINE, OPENED_LINE, PULL_REQUEST_TITLE, PanelTab, TEST_COUNT};
use self::session::{
    CodingAction, CodingState, Decision, OPEN_MS, PageVersion, Stage, TestRun, is_over,
    sendable_text_of, session,
};
use self::status_footer::StatusFooter;
use self::thread::Thread;
use self::work_panel::WorkPanel;

const SHEET_BELOW_REM: f64 = 48.0;

fn work_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn placeholder_of(stage: Stage) -> &'static str {
    if stage == Stage::Idle {
        return "Describe a bug to fix";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask for something else";
    }
    "Coder is working"
}

fn announcement_of(state: &CodingState) -> String {
    if state.stage == Stage::Asking {
        return format!(
            "Coder asks to open the pull request {PULL_REQUEST_TITLE}. Allow or deny it"
        );
    }
    if state.stage == Stage::Opened {
        return OPENED_LINE.to_string();
    }
    if state.stage == Stage::Declined {
        return DECLINED_LINE.to_string();
    }
    if state.test_run == TestRun::Passed {
        return format!("All {TEST_COUNT} tests pass");
    }
    if state.test_run == TestRun::Failed {
        return format!("1 of {TEST_COUNT} tests fails: the bug is reproduced");
    }
    String::new()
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

pub struct Application12 {
    key: Key,
}

component!(Application12);
ndekoui_gpui::default_new!(Application12);

#[allow(dead_code)]
impl Application12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let shell = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let pressed = session.pressed();
        let is_narrow = shell.is_narrow();
        let stage = state.stage;
        let sendable = sendable_text_of(&state);
        let can_send = sendable.is_some();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_sheet_shown = is_narrow && state.is_sheet_open;
        let page_inert = inert_of(is_sheet_shown);
        let announcement = announcement_of(&state);
        let message = spoken_unless(is_autoplaying, &announcement);
        let message = message.to_string();
        let is_send_pressed = pressed == Some("send");
        let placeholder = placeholder_of(stage);

        let send = {
            let can_send = can_send.clone();
            let session = session.clone();
            move |_| {
                if !can_send {
                    return;
                }
                session.act(CodingAction::Sent);
            }
        };
        let decide = {
            let session = session.clone();
            move |decision: Decision| {
                session.act(CodingAction::Decided(decision));
                focus_later("[data-request]");
                if decision == Decision::Denied {
                    return;
                }
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(CodingAction::Opened)
                    },
                    OPEN_MS,
                );
            }
        };
        let open_sheet = {
            let session = session.clone();
            move |_| {
                session.act(CodingAction::Sheet(true));
                focus_later("[data-sheet-close=\"work\"]");
            }
        };
        let close_sheet = {
            let session = session.clone();
            move |_| {
                session.act(CodingAction::Sheet(false));
                focus_later("[data-work-open]");
            }
        };
        let pick_tab = {
            let session = session.clone();
            move |picked: PanelTab| session.act(CodingAction::TabPicked(picked))
        };
        let show_tab = {
            let is_narrow = is_narrow.clone();
            let open_sheet = open_sheet.clone();
            let session = session.clone();
            move |picked: PanelTab| {
                session.act(CodingAction::TabPicked(picked));
                if is_narrow {
                    open_sheet(());
                }
            }
        };
        let preview = {
            let session = session.clone();
            move |view: PageVersion| session.act(CodingAction::Previewed(view))
        };

        ClockGate::new().is_active(is_in_view).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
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
                                .flex_col()
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(Look::new().flex().min_h_0().flex_1().flex_col())
                                .inert(page_inert.is_some())
                                .child(
                                    AppHeader::new(state.clone())
                                        .can_replay(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_| session.restart()
                                        })
                                        .on_open_work(open_sheet),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().min_h_0().flex_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .flex_col()
                                                        .at_container(px(768.0), |look| {
                                                            look.w_96().flex_none()
                                                        })
                                                        .at_container(px(896.0), |look| {
                                                            look.w(rems(27.0))
                                                        }),
                                                )
                                                .role(Role::Main)
                                                .child(
                                                    Thread::new(state.clone())
                                                        .pressed(pressed)
                                                        .is_active(is_in_view)
                                                        .on_show(show_tab)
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
                                                        .child(
                                                            Composer::new()
                                                                .draft(state.draft.clone())
                                                                .placeholder(placeholder)
                                                                .can_send(can_send)
                                                                .is_send_pressed(is_send_pressed)
                                                                .on_draft_change({
                                                                    let session = session.clone();
                                                                    move |text: String| {
                                                                        session.act(
                                                                            CodingAction::Typed(
                                                                                text,
                                                                            ),
                                                                        )
                                                                    }
                                                                })
                                                                .on_send(send),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .pr_3()
                                                        .pb_3()
                                                        .at_container(px(768.0), |look| {
                                                            look.flex()
                                                        }),
                                                )
                                                .role(Role::Complementary)
                                                .aria_label("Diff, tests and preview")
                                                .child(div().look(work_card_look()).when(
                                                    !is_narrow,
                                                    |parent| {
                                                        parent.child(
                                                            WorkPanel::new(
                                                                state.tab,
                                                                state.test_run,
                                                                state.preview,
                                                            )
                                                            .look(Look::new().w_full())
                                                            .hunks_started(state.hunks_started)
                                                            .hunks_done(state.hunks_done)
                                                            .is_active(is_in_view)
                                                            .on_tab_change(pick_tab)
                                                            .on_page_version_change(preview),
                                                        )
                                                    },
                                                )),
                                        ),
                                )
                                .child(
                                    StatusFooter::new()
                                        .tokens(state.tokens)
                                        .cost_usd(state.cost_usd),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("work")
                                .label("Work of the agent")
                                .close_label("Close the work panel")
                                .side(InlineSheetSide::Bottom)
                                .closer(InlineSheetCloser::Grip)
                                .is_open(is_sheet_shown)
                                .panel_look(Look::new().h_4_5().px_4().pb_4())
                                .on_close(close_sheet)
                                .when(is_narrow, |parent| {
                                    parent.child(
                                        WorkPanel::new(state.tab, state.test_run, state.preview)
                                            .look(Look::new().flex_1())
                                            .hunks_started(state.hunks_started)
                                            .hunks_done(state.hunks_done)
                                            .is_active(is_in_view)
                                            .on_tab_change(pick_tab)
                                            .on_page_version_change(preview),
                                    )
                                }),
                        )
                        .child(LiveRegion::new().message(message)),
                )
                .child(session.probe())
                .child(shell.probe()),
        )
    }
}
