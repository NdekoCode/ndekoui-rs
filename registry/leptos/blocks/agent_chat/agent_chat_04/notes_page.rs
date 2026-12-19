use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalendarIcon, FeatherIcon};
use ndekoui_leptos::motion::{
    PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{rise_presence_of, row_presence_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{CALL_TITLE, Note, Owner, Todo, summary_text_of};
use super::item_in;
use super::session::{DoneBy, DoneByMap};

const PAGE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-6";

const PILL: &str =
    "bg-foreground/[0.05] inline-flex h-6 shrink-0 items-center gap-1.5 rounded-full px-2 text-xs";

const TODO_TEXT: &str = "text-[13px] leading-[1.375rem] transition-colors duration-200";

const CHECKBOX: &str = "focus-visible:ring-ring/40 mt-0.5 flex size-[18px] shrink-0 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const UNDO: &str = "text-primary-ink focus-visible:ring-ring/25 cursor-pointer rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

/// A to-do as the list shows it: the to-do and who ticked it, if anyone.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TodoItem {
    todo: Todo,
    done_by: Option<DoneBy>,
}

fn todo_items_of(todos: &[Todo], done_by: &DoneByMap) -> Vec<TodoItem> {
    let items = todos.iter().map(|todo| TodoItem {
        todo: *todo,
        done_by: done_by.get(todo.id).copied(),
    });
    items.collect()
}

fn key_of_note(note: &Note) -> &'static str {
    note.id
}

fn key_of_todo(item: &TodoItem) -> &'static str {
    item.todo.id
}

fn todo_text_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

fn mode_word_of(is_ended: bool) -> &'static str {
    if is_ended {
        return "Summary of the call";
    }
    "Live notes"
}

/// The assistant's mark, or the owner's avatar.
#[component]
fn OwnerMark(owner: Owner) -> impl IntoView {
    if owner.is_assistant {
        return view! {
            <span
                aria-hidden="true"
                class="gem-plate inline-flex size-4 items-center justify-center rounded-full [--gem:var(--primary)]"
            >
                <FeatherIcon class="size-2.5" />
            </span>
        }
        .into_any();
    }
    view! { <Avatar class="size-4" seed=owner.name /> }.into_any()
}

#[component]
fn EmptyLine(text: &'static str) -> impl IntoView {
    view! { <p class="text-muted-foreground py-1.5 text-[13px]">{text}</p> }
}

/// A note written down, opening in when it comes.
#[component]
fn NoteRow(note: Note, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <p class="flex gap-2.5 py-1.5 text-[13px] leading-snug">
                <span
                    aria-hidden="true"
                    class="bg-foreground/40 mt-[7px] size-1 shrink-0 rounded-full"
                ></span>
                {note.text}
            </p>
        </li>
    }
}

/// A to-do with its owner and date: ticked by the person, or by the
/// assistant with a way to undo it.
#[component]
fn TodoRow(
    fallback: TodoItem,
    list: PresenceList<&'static str, TodoItem>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let todo = fallback.todo;
    let done_by = Memo::new(move |_| {
        let item = item_in(&list, &todo.id);
        let current = item.unwrap_or(fallback);
        current.done_by
    });
    let is_done = Signal::derive(move || done_by.get().is_some());
    let is_by_assistant = Signal::derive(move || done_by.get() == Some(DoneBy::Assistant));
    let checked = move || is_done.get().to_string();
    let text_class = move || cn(&[TODO_TEXT, todo_text_of(is_done.get())]);
    let toggle = move |_: leptos::ev::MouseEvent| on_toggle.run(todo.id);

    view! {
        <li class="-mx-1 overflow-hidden px-1" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-wrap items-start gap-x-2.5 gap-y-1 py-1.5">
                <button
                    type="button"
                    role="checkbox"
                    aria-checked=checked
                    aria-label=todo.text
                    on:click=toggle
                    class=CHECKBOX
                >
                    <Show when=move || is_done.get()>
                        <DrawnCheck entrance=DrawnCheckEntrance::Draw />
                    </Show>
                    <Show when=move || !is_done.get()>
                        <span class="hairline-ring ring-foreground/30 hover:ring-foreground/60 size-[18px] rounded-full transition-shadow duration-150"></span>
                    </Show>
                </button>
                <div class="flex min-w-40 flex-1 flex-col">
                    <span class=text_class>{todo.text}</span>
                    <Fold open=is_by_assistant>
                        <span class="text-muted-foreground flex h-6 items-center gap-2 text-xs">
                            "Done by assistant"
                            <button type="button" on:click=toggle class=UNDO>
                                "Undo"
                            </button>
                        </span>
                    </Fold>
                </div>
                <div class="flex items-center gap-1.5 ps-7 @md:ps-0">
                    <span class=PILL>
                        <OwnerMark owner=todo.owner />
                        {todo.owner.name}
                    </span>
                    <span class=cn(&[PILL, "text-muted-foreground tabular-nums"])>
                        <CalendarIcon class="size-3" />
                        {todo.due}
                    </span>
                </div>
            </div>
        </li>
    }
}

/// The page the assistant writes during the call: notes and to-dos as
/// they are said, then, once the call has ended, a summary to copy or
/// share.
#[component]
pub fn NotesPage(
    #[prop(into)] notes: Signal<&'static [Note]>,
    #[prop(into)] todos: Signal<&'static [Todo]>,
    #[prop(into)] done_by: Signal<DoneByMap>,
    #[prop(into)] is_ended: Signal<bool>,
    #[prop(into)] share: Signal<MorphState>,
    on_toggle_todo: Callback<&'static str>,
    on_share: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let rise_motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let mode_word = Signal::derive(move || mode_word_of(is_ended.get()).to_string());
    let has_notes = move || !notes.get().is_empty();
    let has_todos = move || !todos.get().is_empty();
    let note_items = Signal::derive(move || notes.get().to_vec());
    let todo_items = Signal::derive(move || {
        let shown = todos.get();
        done_by.with(|done_by| todo_items_of(shown, done_by))
    });
    let note_list = use_presence_list(note_items, key_of_note, PresenceMode::Sync);
    let todo_list = use_presence_list(todo_items, key_of_todo, PresenceMode::Sync);
    let actions = use_presence(is_ended, rise_motion);
    let summary = Signal::derive(move || summary_text_of(notes.get(), todos.get()));
    let share_summary = move |_: leptos::ev::MouseEvent| on_share.run(());

    view! {
        <section aria-label="Notes" class=PAGE>
            <header class="flex min-h-9 flex-wrap items-center justify-between gap-2">
                <div class="flex flex-col">
                    <h2 class="text-lg leading-tight font-semibold">{CALL_TITLE}</h2>
                    <Swap swap_key=mode_word class="text-muted-foreground text-xs">
                        {mode_word_of(is_ended.get_untracked())}
                    </Swap>
                </div>
                <Show when=move || actions.is_mounted()>
                    <div
                        class="flex items-center gap-1.5"
                        style=move || actions.style()
                        node_ref=actions.node()
                    >
                        <CopyButton text=summary label="Copy the summary" />
                        <MorphButton
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            state=share
                            labels=MorphLabels::new("Share with the team", "Sharing", "Shared")
                            on_click=share_summary
                        />
                    </div>
                </Show>
            </header>

            <div class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-xs">"Notes"</h3>
                <Show when=move || !has_notes()>
                    <EmptyLine text="Notes are written here as they are said" />
                </Show>
                <ul class="flex flex-col">
                    <For each=move || note_list.rows() key=|row| row.key let:row>
                        <NoteRow note=row.item presence=row.presence motion=row_motion />
                    </For>
                </ul>
            </div>

            <div class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-xs">"To-dos"</h3>
                <Show when=move || !has_todos()>
                    <EmptyLine text="To-dos get an owner and a date when they come up" />
                </Show>
                <ul class="flex flex-col">
                    <For each=move || todo_list.rows() key=|row| row.key let:row>
                        <TodoRow
                            fallback=row.item
                            list=todo_list
                            presence=row.presence
                            motion=row_motion
                            on_toggle=on_toggle_todo
                        />
                    </For>
                </ul>
            </div>
        </section>
    }
}
