pub mod call_panel;
pub mod data;
pub mod notes_page;
pub mod session;

use dioxus::prelude::*;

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

/// The first `count` items, or all of them when there are fewer.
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

/// A voice call with an assistant: a disc breathes with whoever speaks,
/// the transcript scrolls under it, and beside it the assistant writes
/// notes and to-dos as they are said. Once the call ends the page is a
/// summary to copy or share.
#[component]
pub fn AgentChat04() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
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
    let share = move |_: ()| {
        session.act(VoiceAction::Sharing);
        let shared = move || session.act(VoiceAction::Shared);
        timeouts.schedule(shared, u64::from(SHARE_MS));
    };

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6",
                div { class: "mx-auto flex max-w-5xl flex-col gap-3 @3xl:flex-row @3xl:items-start",
                    div { class: "@3xl:w-80 @3xl:shrink-0",
                        CallPanel {
                            status: state.status,
                            mode,
                            is_muted: state.is_muted,
                            lines,
                            started_at: state.started_at,
                            ended_at: state.ended_at,
                            is_active: is_in_view,
                            pressed: session.pressed(),
                            on_toggle_mute: move |_| session.act(VoiceAction::Muted),
                            on_end: move |_| session.act(VoiceAction::Ended),
                            footer: rsx! {
                                ReplayButton {
                                    is_shown: can_call_again,
                                    on_replay: move |_| session.restart(),
                                    label: "Call again",
                                }
                            },
                        }
                    }
                    NotesPage {
                        notes,
                        todos,
                        done_by: state.done_by.clone(),
                        is_ended,
                        share: state.share,
                        on_toggle_todo: move |id| session.act(VoiceAction::Toggled(id)),
                        on_share: share,
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
