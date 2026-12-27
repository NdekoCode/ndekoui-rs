use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, TrashIcon};

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::textarea::Textarea;

use super::model::{Course, Note, clock_of};

const STAMP: &str = "text-primary-ink hover:bg-primary/10 focus-visible:ring-ring/25 h-6 shrink-0 cursor-pointer rounded-md px-1.5 text-xs font-medium tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn NoteRow(note: Note, course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let id = note.id;
    let at = note.at;
    let clock = clock_of(at);
    let go_label = format!("Go to {clock}");
    let delete_label = format!("Delete the note at {clock}");
    view! {
        <li class="group flex items-start gap-2 rounded-lg p-2 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <button
                type="button"
                aria-label=go_label
                class=STAMP
                on:click=move |_| player.seek(at)
            >
                {clock}
            </button>
            <p class="min-w-0 flex-1 pt-0.5 text-[13px] wrap-anywhere">{note.text}</p>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=delete_label
                on_click=move |_| course.update(|course| course.drop_note(id))
            >
                <TrashIcon />
            </Button>
        </li>
    }
}

#[component]
pub fn Notes(course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let notes = Memo::new(move |_| course.with(Course::shown_notes));
    let is_empty = move || notes.with(Vec::is_empty);
    let draft = Signal::derive(move || course.with(|course| course.draft.clone()));
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let clock = move || clock_of(player.position());
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let at = player.position.get_untracked();
        course.update(|course| course.add_note(at));
    };
    view! {
        <div class="flex flex-col gap-3">
            <form
                on:submit=add
                on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
                class="flex flex-col gap-2 px-1"
            >
                <Textarea
                    attr:aria-label="Your note"
                    attr:placeholder="What do you want to remember"
                    attr:rows="2"
                    value=draft
                    on_value_change=move |text: String| {
                        course.update(|course| course.draft = text);
                    }
                />
                <Button
                    r#type="submit"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_blank
                    class="self-end"
                >
                    <PlusIcon />
                    <span class="tabular-nums">"Add at " {clock}</span>
                </Button>
            </form>
            <Show when=is_empty>
                <EmptyState
                    title="No note on this lesson"
                    description="A note keeps the moment you wrote it."
                />
            </Show>
            <ul aria-label="Notes of this lesson" class="flex flex-col">
                <For each=move || notes.get() key=|note| note.id let:note>
                    <NoteRow note=note course=course player=player />
                </For>
            </ul>
        </div>
    }
}
