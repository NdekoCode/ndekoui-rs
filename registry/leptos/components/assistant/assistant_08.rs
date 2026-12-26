use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::{CheckIcon, PencilIcon, PlusIcon, Trash2Icon, UndoIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::switch::Switch;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_focus_on_mount};

const START: [(&str, &str); 5] = [
    ("Prefers short replies", "You said it on 3 June"),
    (
        "Works from Bergen, Monday to Thursday",
        "From your calendar, 28 May",
    ),
    ("Eats no nuts", "You said it on 12 May"),
    ("Writes to clients in English", "Noticed in 14 emails"),
    ("Visits the workshop this Friday", "Forgotten after Friday"),
];

#[derive(Clone, PartialEq)]
struct Memory {
    id: usize,
    text: String,
    origin: String,
}

#[derive(Clone, PartialEq)]
struct Forgotten {
    place: usize,
    memory: Memory,
}

fn starting_memories() -> Vec<Memory> {
    let entries = START.into_iter().enumerate();
    let memories = entries.map(|(id, (text, origin))| Memory {
        id,
        text: text.to_string(),
        origin: origin.to_string(),
    });
    memories.collect()
}

fn next_id_of(memories: &[Memory]) -> usize {
    let highest = memories.iter().map(|memory| memory.id).max();
    let after = highest.map_or(0, |highest| highest + 1);
    after.max(START.len())
}

fn edit_id_of(base: &str, id: usize) -> String {
    format!("{base}-edit-{id}")
}

fn undo_id_of(base: &str) -> String {
    format!("{base}-undo")
}

fn status_of(count: usize, is_on: bool) -> String {
    let things = count_of(count, "thing", None);
    if !is_on {
        return format!("Paused. {things} kept, none used");
    }
    format!("{things} remembered")
}

fn list_class_of(is_on: bool) -> &'static str {
    if is_on {
        return "flex flex-col gap-1.5 transition-opacity duration-200";
    }
    "flex flex-col gap-1.5 opacity-55 transition-opacity duration-200"
}

fn rewritten(memories: &[Memory], id: usize, text: &str) -> Vec<Memory> {
    let mut next = memories.to_vec();
    for memory in next.iter_mut() {
        if memory.id == id {
            memory.text = text.to_string();
            memory.origin = "Edited by you, just now".to_string();
        }
    }
    next
}

#[derive(Clone, Copy)]
struct Board {
    memories: RwSignal<Vec<Memory>>,
    editing: RwSignal<Option<usize>>,
    forgotten: RwSignal<Option<Forgotten>>,
    base: RwSignal<String>,
}

impl Board {
    fn stop_edit(self, id: usize) {
        self.editing.set(None);
        focus_on(&edit_id_of(&self.base.read_untracked(), id));
    }
}

#[component]
fn EditForm(id: usize, text: Signal<String>, board: Board) -> impl IntoView {
    let field = use_focus_on_mount();
    let draft = RwSignal::new(text.get_untracked());
    let change = move |next: String| draft.set(next);
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.with_untracked(|current| current.trim().to_string());
        if !text.is_empty() {
            let next = board
                .memories
                .with_untracked(|current| rewritten(current, id, &text));
            board.memories.set(next);
        }
        board.stop_edit(id);
    };
    let leave = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            board.stop_edit(id);
        }
    };
    let cancel = move |_: ev::MouseEvent| board.stop_edit(id);
    view! {
        <form
            class="flex min-w-0 flex-1 items-center gap-1"
            on:submit=save
            on:keydown=leave
        >
            <Input
                node_ref=field
                value=draft
                class="bg-card"
                attr:aria-label="Edit this memory"
                on_value_change=change
            />
            <Button
                r#type="submit"
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                attr:aria-label="Save"
            >
                <CheckIcon />
            </Button>
            <Button
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                attr:aria-label="Cancel the edit"
                on_click=cancel
            >
                <XIcon />
            </Button>
        </form>
    }
}

#[component]
fn MemoryRow(memory: Memory, board: Board) -> impl IntoView {
    let id = memory.id;
    let current = Memo::new(move |previous: Option<&Memory>| {
        let found = board
            .memories
            .with(|entries| entries.iter().find(|entry| entry.id == id).cloned());
        let kept = found.or_else(|| previous.cloned());
        kept.unwrap_or_else(|| memory.clone())
    });
    let text = Signal::derive(move || current.get().text);
    let origin = move || current.get().origin;
    let edit = move |_: ev::MouseEvent| board.editing.set(Some(id));
    let forget = move |_: ev::MouseEvent| {
        let place = board
            .memories
            .with_untracked(|entries| entries.iter().position(|entry| entry.id == id));
        let Some(place) = place else {
            return;
        };
        let memory = current.get_untracked();
        board
            .memories
            .update(|entries| entries.retain(|entry| entry.id != id));
        board.forgotten.set(Some(Forgotten { place, memory }));
        board.editing.set(None);
        focus_on(&undo_id_of(&board.base.read_untracked()));
    };
    let resting = move || {
        view! {
            <div class="min-w-0 flex-1">
                <p class="text-[13px] break-words">{move || text.get()}</p>
                <p class=HINT>{origin}</p>
            </div>
            <Button
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                attr:id=edit_id_of(&board.base.read_untracked(), id)
                attr:aria-label=move || format!("Edit: {}", text.get())
                on_click=edit
            >
                <PencilIcon />
            </Button>
            <Button
                size=ButtonSize::IconSm
                variant=ButtonVariant::Ghost
                attr:aria-label=move || format!("Forget: {}", text.get())
                on_click=forget
            >
                <Trash2Icon />
            </Button>
        }
    };
    view! {
        <li class=cn(&[WELL, ENTER, "flex min-h-14 items-center gap-1 py-2 ps-3 pe-2"])>
            <Show when=move || board.editing.get() == Some(id) fallback=resting>
                <EditForm id=id text=text board=board />
            </Show>
        </li>
    }
}

#[component]
pub fn Assistant08() -> impl IntoView {
    let memories = RwSignal::new(starting_memories());
    let is_on = RwSignal::new(true);
    let editing = RwSignal::new(None::<usize>);
    let added = RwSignal::new(String::new());
    let forgotten = RwSignal::new(None::<Forgotten>);
    let base = RwSignal::new(use_id());
    let board = Board {
        memories,
        editing,
        forgotten,
        base,
    };
    let count = move || memories.with(Vec::len);
    let change_on = move |next: bool| is_on.set(next);
    let change_added = move |next: String| added.set(next);
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = added.with_untracked(|current| current.trim().to_string());
        if text.is_empty() {
            return;
        }
        let id = memories.with_untracked(|current| next_id_of(current));
        let origin = "Added by you, just now".to_string();
        memories.update(|current| current.insert(0, Memory { id, text, origin }));
        added.set(String::new());
    };
    let bring_back = move |_: ev::MouseEvent| {
        let last = forgotten.try_update(Option::take).flatten();
        if let Some(last) = last {
            let place = last.place.min(memories.with_untracked(Vec::len));
            let id = memories.with_untracked(|current| next_id_of(current));
            let memory = Memory { id, ..last.memory };
            memories.update(|current| current.insert(place, memory));
            focus_on(&edit_id_of(&base.read_untracked(), id));
        }
    };
    let undo_label = move || {
        let last = forgotten.get();
        let text = last.map(|last| last.memory.text);
        format!("Bring back: {}", text.unwrap_or_default())
    };

    view! {
        <PanelCard
            class="max-w-lg"
            title="What the assistant remembers"
            hint="Used in every new chat. Correct it or make it forget."
            note="Example entries."
            action=move || {
                view! {
                    <Label class="font-normal">
                        "Use memory" <Switch checked=is_on on_checked_change=change_on />
                    </Label>
                }
            }
        >
            <form class="flex gap-1.5" on:submit=add>
                <Input
                    value=added
                    attr:aria-label="Something to remember"
                    attr:placeholder="Something to remember"
                    on_value_change=change_added
                />
                <Button r#type="submit" variant=ButtonVariant::Outline>
                    <PlusIcon />
                    "Remember"
                </Button>
            </form>
            <Show when=move || count() == 0>
                <p class="text-muted-foreground py-8 text-center text-[13px]">
                    "Nothing is remembered. New chats start from zero."
                </p>
            </Show>
            <ul class=move || list_class_of(is_on.get())>
                <For each=move || memories.get() key=|memory| memory.id let:memory>
                    <MemoryRow memory=memory board=board />
                </For>
            </ul>
            <div class="flex min-h-8 items-center justify-between gap-2">
                <span aria-live="polite" class=HINT>
                    {move || status_of(count(), is_on.get())}
                </span>
                <Show when=move || forgotten.with(Option::is_some)>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        class="min-w-0"
                        attr:id=undo_id_of(&base.read_untracked())
                        attr:aria-label=undo_label
                        on_click=bring_back
                    >
                        <UndoIcon />
                        "Bring back the last one"
                    </Button>
                </Show>
            </div>
        </PanelCard>
    }
}
