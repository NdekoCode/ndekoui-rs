use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{AudioLinesIcon, MicIcon, SearchIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::dom::{focus_later, hold_typing};
use super::model::{Meeting, Phase, clock_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer flex-col gap-0.5 rounded-lg px-2.5 py-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn status_of(meeting: &Meeting) -> String {
    if !meeting.is_finished {
        return "Not finished".to_string();
    }
    let left = meeting.open_actions();
    if left == 0 {
        return "All done".to_string();
    }
    let actions = count_of(left, "action", None);
    format!("{actions} left")
}

fn when_of(meeting: &Meeting) -> String {
    let length = clock_of(meeting.heard);
    format!("{}, {length}", meeting.when)
}

fn show_meeting(store: Store, id: u32) {
    act(store, |recorder| recorder.show(id));
    focus_later("[data-sheet-open=\"meetings\"]");
}

fn start_recording(store: Store) {
    act(store, |recorder| recorder.start());
    focus_later("[aria-label=\"Mark this moment\"]");
}

#[component]
fn MeetingRow(store: Store, id: u32) -> impl IntoView {
    let meeting = Memo::new(move |_| store.with(|recorder| recorder.meeting_of(id).cloned()));
    let is_open = Memo::new(move |_| store.with(|recorder| recorder.open == id));
    let title =
        move || meeting.with(|meeting| meeting.as_ref().map(|meeting| meeting.title.clone()));
    let is_live = move || {
        meeting.with(|meeting| meeting.as_ref().is_some_and(|meeting| !meeting.is_finished))
    };
    let when = move || meeting.with(|meeting| meeting.as_ref().map(when_of));
    let status = move || meeting.with(|meeting| meeting.as_ref().map(status_of));
    view! {
        <li>
            <button
                type="button"
                aria-current=move || is_open.get().then_some("page")
                class=move || cn(&[ROW, row_tone_of(is_open.get())])
                on:click=move |_| show_meeting(store, id)
            >
                <span class="flex min-w-0 items-center gap-2">
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{title}</span>
                    <Show when=is_live>
                        <span
                            aria-hidden="true"
                            class="bg-destructive size-1.5 shrink-0 rounded-full"
                        ></span>
                    </Show>
                </span>
                <span class="text-muted-foreground flex min-w-0 items-center justify-between gap-2 text-xs tabular-nums">
                    <span class="truncate">{when}</span>
                    <span class="shrink-0">{status}</span>
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn Meetings(store: Store) -> impl IntoView {
    let query = Signal::derive(move || store.with(|recorder| recorder.query.clone()));
    let listed = Memo::new(move |_| store.with(|recorder| recorder.listed()));
    let is_busy = Memo::new(move |_| store.with(|recorder| recorder.phase != Phase::Idle));
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            act(store, |recorder| recorder.query = String::new());
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-3">
            <div class="flex h-8 shrink-0 items-center gap-2 px-2">
                <AudioLinesIcon class="text-primary-ink size-4.5" />
                <span class="text-sm font-semibold">"Earshot"</span>
            </div>
            <Button
                class="w-full"
                disabled=is_busy
                on_click=move |_: ev::MouseEvent| start_recording(store)
            >
                <MicIcon />
                "Record a meeting"
            </Button>
            <Show when=move || is_busy.get()>
                <p class="text-muted-foreground px-2 text-xs">
                    "Finish the current recording to start another."
                </p>
            </Show>
            <div role="search" class="relative">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search meetings"
                    attr:placeholder="Search meetings"
                    class="ps-8"
                    value=query
                    on_value_change=move |text: String| {
                        act(store, |recorder| recorder.query = text);
                    }
                    on:keydown=press
                />
            </div>
            <nav aria-label="Meetings" class="min-h-0 flex-1 overflow-y-auto">
                <Show when=move || listed.with(Vec::is_empty)>
                    <p class="text-muted-foreground px-2 py-6 text-center text-[13px]">
                        "No meeting has this name."
                    </p>
                </Show>
                <ul class="flex flex-col gap-px">
                    <For
                        each=move || listed.get()
                        key=|id| *id
                        children=move |id| view! { <MeetingRow store=store id=id /> }
                    />
                </ul>
            </nav>
        </div>
    }
}
