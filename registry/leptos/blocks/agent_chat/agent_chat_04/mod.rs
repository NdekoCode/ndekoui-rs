pub mod call_panel;
pub mod data;
pub mod notes_page;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::PresenceList;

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

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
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
pub fn AgentChat04() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let is_autoplaying = session.is_autoplaying;
    let is_in_view = session.is_in_view;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let status = Memo::new(move |_| state.with(|state| state.status));
    let is_muted = Memo::new(move |_| state.with(|state| state.is_muted));
    let lines = Memo::new(move |_| state.with(|state| shown_of(&TRANSCRIPT, state.lines_shown)));
    let notes = Memo::new(move |_| state.with(|state| shown_of(&NOTES, state.notes_shown)));
    let todos = Memo::new(move |_| state.with(|state| shown_of(&TODOS, state.todos_shown)));
    let done_by = Memo::new(move |_| state.with(|state| state.done_by.clone()));
    let started_at = Memo::new(move |_| state.with(|state| state.started_at));
    let ended_at = Memo::new(move |_| state.with(|state| state.ended_at));
    let share = Memo::new(move |_| state.with(|state| state.share));
    let mode = Signal::derive(move || {
        let latest_line = lines.get().last();
        let speaker = latest_line.map(|line| line.speaker);
        disc_mode_of(status.get(), is_muted.get(), speaker)
    });
    let is_ended = Signal::derive(move || status.get() == CallStatus::Ended);
    let can_call_again = Signal::derive(move || {
        let has_ended = is_ended.get();
        let is_demonstrating = is_autoplaying.get();
        has_ended && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let latest_todo = todos.get().last();
        let latest_text = latest_todo.map(|todo| todo.text);
        let announcement = announcement_of(status.get(), latest_text);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let toggle_mute = Callback::new(move |_: ()| act.run(VoiceAction::Muted));
    let end_call = Callback::new(move |_: ()| act.run(VoiceAction::Ended));
    let toggle_todo = Callback::new(move |id: &'static str| act.run(VoiceAction::Toggled(id)));
    let share_summary = Callback::new(move |_: ()| {
        act.run(VoiceAction::Sharing);
        let shared = move || act.run(VoiceAction::Shared);
        timeouts.schedule(shared, u64::from(SHARE_MS));
    });
    let footer = move || {
        view! { <ReplayButton is_shown=can_call_again on_replay=restart label="Call again" /> }
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-3 @3xl:flex-row @3xl:items-start">
                    <div class="@3xl:w-80 @3xl:shrink-0">
                        <CallPanel
                            status=status
                            mode=mode
                            is_muted=is_muted
                            lines=lines
                            started_at=started_at
                            ended_at=ended_at
                            is_active=is_in_view
                            pressed=session.pressed
                            on_toggle_mute=toggle_mute
                            on_end=end_call
                            footer=footer
                        />
                    </div>
                    <NotesPage
                        notes=notes
                        todos=todos
                        done_by=done_by
                        is_ended=is_ended
                        share=share
                        on_toggle_todo=toggle_todo
                        on_share=share_summary
                    />
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
