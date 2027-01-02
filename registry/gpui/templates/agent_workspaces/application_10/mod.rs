pub mod activity_timeline;
pub mod app_header;
pub mod cited_answer;
pub mod composer;
pub mod data;
pub mod memo_panel;
pub mod session;
pub mod share_request;
pub mod thread;

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_header::AppHeader;
use self::composer::Composer;
use self::data::{KEPT_LINE, RECEIVERS, SHARED_LINE, seed_of};
use self::memo_panel::MemoPanel;
use self::session::{
    Decision, ResearchAction, ResearchState, SHARE_MS, Stage, is_over, sendable_text_of, session,
};
use self::share_request::people_of;
use self::thread::Thread;

const SHEET_BELOW_REM: f64 = 48.0;

fn memo_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_0()
        .flex_1()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn placeholder_of(stage: Stage) -> &'static str {
    if stage == Stage::Idle {
        return "Ask a question about your workspace";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask a follow-up";
    }
    "Researcher is working"
}

fn announcement_of(stage: Stage) -> String {
    match stage {
        Stage::Researching => "Researcher is reading the workspace".to_string(),
        Stage::Answered => "The answer and the memo are ready".to_string(),
        Stage::Asking => {
            let people = people_of(RECEIVERS.len());
            format!("Researcher asks to share the memo with {people}. Allow or deny it")
        }
        Stage::Shared => SHARED_LINE.to_string(),
        Stage::Kept => KEPT_LINE.to_string(),
        _ => String::new(),
    }
}

fn step_in_progress_of(state: &ResearchState) -> Option<&'static str> {
    let mut runs = state.activity.iter();
    let running = runs.find(|run| run.status == CallStatus::Running)?;
    let seed = seed_of(running.id);
    Some(seed.title)
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

pub struct Application10 {
    key: Key,
}

component!(Application10);
ndekoui_gpui::default_new!(Application10);

#[allow(dead_code)]
impl Application10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = session();
        let session = use_session(window, cx, config);
        let timeouts = use_timeouts(window, cx);
        let narrow = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let is_narrow = narrow.is_narrow();
        let stage = state.stage;
        let sendable = sendable_text_of(&state);
        let can_send = sendable.is_some();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let is_sheet_shown = is_narrow && state.is_sheet_open;
        let is_memo_being_written = state.sections_started > state.sections_done;
        let announcement = announcement_of(stage);
        let said = spoken_unless(is_autoplaying, &announcement);
        let message = said.to_string();
        let is_send_pressed = pressed == Some("send");
        let step_in_progress = step_in_progress_of(&state);
        let send = {
            let can_send = can_send.clone();
            let session = session.clone();
            move |()| {
                if !can_send {
                    return;
                }
                session.act(ResearchAction::Sent);
            }
        };
        let type_draft = {
            let session = session.clone();
            move |text: String| session.act(ResearchAction::Typed(text))
        };
        let decide = {
            let session = session.clone();
            move |decision: Decision| {
                session.act(ResearchAction::Decided(decision));
                focus_later("[data-request]");
                if decision == Decision::Denied {
                    return;
                }
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(ResearchAction::Shared)
                    },
                    SHARE_MS,
                );
            }
        };
        let open_sheet = {
            let session = session.clone();
            move |()| {
                session.act(ResearchAction::Sheet(true));
                focus_later("[data-sheet-close=\"memo\"]");
            }
        };
        let close_sheet = {
            let session = session.clone();
            move |()| {
                session.act(ResearchAction::Sheet(false));
                focus_later("[data-memo-open]");
            }
        };
        let toggle_section = {
            let session = session.clone();
            move |id: &'static str| session.act(ResearchAction::SectionToggled(id))
        };

        ClockGate::new().is_active(is_in_view).child(
            html::tag()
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
                                .inert(inert_of(is_sheet_shown).is_some())
                                .child(
                                    AppHeader::new(stage)
                                        .cost_usd(state.cost_usd)
                                        .is_memo_being_written(is_memo_being_written)
                                        .can_replay(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |()| session.restart()
                                        })
                                        .on_open_memo(open_sheet),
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
                                                        .flex_col(),
                                                )
                                                .role(Role::Main)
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
                                                        .child(
                                                            Composer::new()
                                                                .draft(state.draft.clone())
                                                                .placeholder(placeholder_of(stage))
                                                                .can_send(can_send)
                                                                .is_send_pressed(is_send_pressed)
                                                                .on_draft_change(type_draft)
                                                                .on_send(send),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .w(rems(22.0))
                                                        .flex_shrink_0()
                                                        .pr_3()
                                                        .pb_3()
                                                        .at_container(px(768.0), |look| look.flex())
                                                        .at_container(px(896.0), |look| {
                                                            look.w(rems(26.0))
                                                        }),
                                                )
                                                .role(Role::Complementary)
                                                .aria_label("Memo")
                                                .child(div().look(memo_card_look()).when(
                                                    !is_narrow,
                                                    |parent| {
                                                        parent.child(
                                                            MemoPanel::new(
                                                                stage,
                                                                state.folded_sections.clone(),
                                                            )
                                                            .look(Look::new().w_full())
                                                            .sections_started(
                                                                state.sections_started,
                                                            )
                                                            .sections_done(state.sections_done)
                                                            .step_in_progress(None)
                                                            .pressed(pressed)
                                                            .is_active(is_in_view)
                                                            .on_toggle_section(toggle_section),
                                                        )
                                                    },
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                                .name("memo")
                                .label("Memo")
                                .close_label("Close the memo")
                                .side(InlineSheetSide::Bottom)
                                .closer(InlineSheetCloser::Grip)
                                .is_open(is_sheet_shown)
                                .panel_look(Look::new().h_4_5().px_4().pb_4())
                                .on_close(close_sheet)
                                .when(is_narrow, |parent| {
                                    parent.child(
                                        MemoPanel::new(stage, state.folded_sections.clone())
                                            .look(Look::new().flex_1())
                                            .sections_started(state.sections_started)
                                            .sections_done(state.sections_done)
                                            .step_in_progress(step_in_progress)
                                            .pressed(pressed)
                                            .is_active(is_in_view)
                                            .on_toggle_section(toggle_section),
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
