pub mod call_panel;
pub mod data;
pub mod notes_page;
pub mod session;

use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::call_panel::{CallPanel, disc_mode_of};
use self::data::{NOTES, TODOS, TRANSCRIPT};
use self::notes_page::NotesPage;
use self::session::{CallStatus, SHARE_MS, VoiceAction, session};

fn shown_of<T>(items: &'static [T], count: usize) -> &'static [T] {
    let end = count.min(items.len());
    &items[..end]
}

fn announcement_of(status: CallStatus, latest_todo: Option<&str>) -> String {
    if status == CallStatus::Ended {
        return "Call ended. The page is now a summary you can copy or share.".to_string();
    }
    let Some(todo) = latest_todo else {
        return String::new();
    };
    format!("To-do added: {todo}")
}

pub struct AgentChat04 {
    key: Key,
}

component!(AgentChat04);
ndekoui_gpui::default_new!(AgentChat04);

#[allow(dead_code)]
impl AgentChat04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentChat04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let lines = shown_of(&TRANSCRIPT, state.lines_shown);
        let notes = shown_of(&NOTES, state.notes_shown);
        let todos = shown_of(&TODOS, state.todos_shown);
        let latest_line = lines.last();
        let speaker = latest_line.map(|line| line.speaker);
        let mode = disc_mode_of(state.status, state.is_muted, speaker);
        let is_ended = state.status == CallStatus::Ended;
        let latest_todo = todos.last();
        let latest_text = latest_todo.map(|todo| todo.text);
        let announcement = announcement_of(state.status, latest_text);
        let message = spoken_unless(is_autoplaying, &announcement);
        let can_call_again = is_ended && !is_autoplaying;
        let share = {
            let session = session.clone();
            move |_: ()| {
                session.act(VoiceAction::Sharing);
                let shared = {
                    let session = session.clone();
                    move || session.act(VoiceAction::Shared)
                };
                timeouts.schedule(shared, u64::from(SHARE_MS));
            }
        };

        ClockGate::new().is_active(is_in_view).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full()
                        .p_3()
                        .at_container(px(768.0), |look| look.p_6()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(64.0))
                                .flex_col()
                                .gap_3()
                                .at_container(px(768.0), |look| look.flex_row().items_start()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new().at_container(px(768.0), |look| {
                                        look.w_80().flex_shrink_0()
                                    }),
                                )
                                .child(
                                    CallPanel::new(state.status, mode, lines)
                                        .is_muted(state.is_muted)
                                        .started_at(state.started_at)
                                        .ended_at(state.ended_at)
                                        .is_active(is_in_view)
                                        .pressed(session.pressed())
                                        .on_toggle_mute({
                                            let session = session.clone();
                                            move |_| session.act(VoiceAction::Muted)
                                        })
                                        .on_end({
                                            let session = session.clone();
                                            move |_| session.act(VoiceAction::Ended)
                                        })
                                        .footer(
                                            ReplayButton::new()
                                                .is_shown(can_call_again)
                                                .on_replay({
                                                    let session = session.clone();
                                                    move |_| session.restart()
                                                })
                                                .label("Call again")
                                                .into_any_element(),
                                        ),
                                ),
                        )
                        .child(
                            NotesPage::new(notes, todos, state.share)
                                .done_by(state.done_by.clone())
                                .is_ended(is_ended)
                                .on_toggle_todo({
                                    let session = session.clone();
                                    move |id| session.act(VoiceAction::Toggled(id))
                                })
                                .on_share(share),
                        ),
                )
                .child(LiveRegion::new().message(message.to_string()))
                .child(session.probe()),
        )
    }
}
