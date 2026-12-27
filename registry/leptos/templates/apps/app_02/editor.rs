use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArchiveRestoreIcon, CheckIcon, ChevronLeftIcon, FolderIcon, IconProps, PinIcon, PinOffIcon,
    StickyNoteIcon, TrashIcon, XIcon,
};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::block_row::{BlockRow, kind_icon_of};
use super::dom::{Caret, block_field, focus_later, hold_typing};
use super::model::{BLOCK_KINDS, BlockKind, Doomed, Folder, kind_name_of, words_in};
use super::store::{Store, act};

const TAG_FIELD: &str = "placeholder:text-muted-foreground focus-visible:ring-ring/25 h-6 w-24 rounded-full bg-transparent px-2 text-xs outline-none focus-visible:ring-[3px]";

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin this note";
    }
    "Pin this note"
}

fn trash_note(store: Store, id: u32) {
    act(store, |notebook| notebook.trash(id));
    let restore = move |_: &ev::MouseEvent| act(store, |notebook| notebook.restore(id));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Note moved to the trash", options);
}

fn append_block(store: Store, kind: BlockKind) {
    let mut added = None;
    act(store, |notebook| added = notebook.append(kind));
    if let Some(id) = added {
        focus_later(block_field(id), Caret::Start);
    }
}

fn enter_text(store: Store) {
    let notebook = store.read_untracked();
    let first = notebook.open_note().and_then(|note| note.blocks.first());
    if let Some(block) = first {
        focus_later(block_field(block.id), Caret::End);
    }
}

fn folder_item(
    store: Store,
    id: u32,
    choice: Folder,
    folder: Memo<Option<u32>>,
) -> impl IntoView + use<> {
    let target = choice.id;
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
            act(store, |notebook| notebook.move_to(id, Some(target)));
        }>
            <FolderIcon />
            <span class="min-w-0 flex-1 truncate">{choice.name}</span>
            <Show when=move || folder.get() == Some(target)>
                <CheckIcon />
            </Show>
        </DropdownMenuItem>
    }
}

#[component]
fn FolderMenu(store: Store, id: u32) -> impl IntoView {
    let folder =
        Memo::new(move |_| store.with(|notebook| notebook.note(id).and_then(|note| note.folder)));
    let name = Memo::new(move |_| store.with(|notebook| notebook.folder_name(folder.get())));
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger, "text-muted-foreground min-w-0"]);
    let trigger_label = move || format!("Move to another folder, now in {}", name.get());
    let choices = move || {
        let folders = store.with(|notebook| notebook.folders.clone()).into_iter();
        let folders = folders.map(move |choice| folder_item(store, id, choice, folder));
        folders.collect_view()
    };
    let is_loose = Signal::derive(move || folder.get().is_none());
    let take_out = move |_: ev::MouseEvent| act(store, |notebook| notebook.move_to(id, None));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <FolderIcon />
                <span class="truncate">{move || name.get()}</span>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-52">
                {choices}
                <DropdownMenuItem disabled=is_loose on_click=take_out>
                    <XIcon />
                    "Take out of the folder"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn LiveTools(store: Store, id: u32) -> impl IntoView {
    let is_pinned = Memo::new(move |_| {
        store.with(|notebook| notebook.note(id).is_some_and(|note| note.is_pinned))
    });
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=move || pin_label_of(is_pinned.get())
            attr:aria-pressed=move || is_pinned.get().to_string()
            class="aria-pressed:text-primary-ink"
            on_click=move |_: ev::MouseEvent| act(store, |notebook| notebook.toggle_pin(id))
        >
            <Show when=move || is_pinned.get() fallback=|| view! { <PinIcon /> }>
                <PinOffIcon />
            </Show>
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label="Move this note to the trash"
            on_click=move |_: ev::MouseEvent| trash_note(store, id)
        >
            <TrashIcon />
        </Button>
    }
}

#[component]
fn TrashTools(store: Store, id: u32) -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            class="text-destructive-ink"
            on_click=move |_: ev::MouseEvent| {
                act(store, |notebook| notebook.doomed = Some(Doomed::Note(id)));
            }
        >
            "Delete for good"
        </Button>
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            on_click=move |_: ev::MouseEvent| act(store, |notebook| notebook.restore(id))
        >
            <ArchiveRestoreIcon />
            "Restore note"
        </Button>
    }
}

fn tag_chip(store: Store, tag: String, is_locked: Signal<bool>) -> impl IntoView {
    let label = tag.clone();
    let tag = StoredValue::new(tag);
    let remove = move |_| {
        act(store, |notebook| {
            tag.with_value(|tag| notebook.remove_tag(tag));
        });
    };
    view! {
        <li class="bg-foreground/[0.05] text-muted-foreground flex h-6 items-center gap-0.5 rounded-full ps-2.5 pe-1 text-xs transition-opacity duration-150 starting:opacity-0">
            <span class="max-w-32 truncate">{label}</span>
            <Show when=move || !is_locked.get()>
                <button
                    type="button"
                    aria-label=format!("Remove the tag {}", tag.get_value())
                    class="hover:text-foreground focus-visible:ring-ring/25 grid size-5 cursor-pointer place-items-center rounded-full outline-none focus-visible:ring-[3px]"
                    on:click=remove
                >
                    <XIcon class="size-3" />
                </button>
            </Show>
        </li>
    }
}

#[component]
fn Tags(store: Store, id: u32, #[prop(into)] is_locked: Signal<bool>) -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let tags = Memo::new(move |_| {
        let tags = store.with(|notebook| notebook.note(id).map(|note| note.tags.clone()));
        tags.unwrap_or_default()
    });
    let keep = move || {
        let tag = typed.get_untracked();
        typed.set(String::new());
        let is_blank = tag.trim().is_empty();
        if !is_blank {
            act(store, |notebook| notebook.add_tag(&tag));
        }
    };
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        let is_comma = event.key() == ",";
        let ends_tag = is_comma || event.key() == "Enter";
        if ends_tag {
            event.prevent_default();
            keep();
        }
    };
    view! {
        <ul aria-label="Tags on this note" class="flex flex-wrap items-center gap-1">
            <For
                each=move || tags.get()
                key=|tag| tag.clone()
                children=move |tag| tag_chip(store, tag, is_locked)
            />
            <Show when=move || !is_locked.get()>
                <li>
                    <input
                        type="text"
                        aria-label="Add a tag"
                        placeholder="Add a tag"
                        maxlength="24"
                        class=TAG_FIELD
                        prop:value=move || typed.get()
                        on:input=move |event| typed.set(event_target_value(&event))
                        on:blur=move |_| keep()
                        on:keydown=press
                    />
                </li>
            </Show>
        </ul>
    }
}

fn add_button(store: Store, kind: BlockKind) -> impl IntoView {
    let icon = kind_icon_of(kind);
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            class="text-muted-foreground"
            on_click=move |_: ev::MouseEvent| append_block(store, kind)
        >
            {icon(IconProps::builder().build())}
            {kind_name_of(kind)}
        </Button>
    }
}

#[component]
fn AddBlocks(store: Store) -> impl IntoView {
    let buttons = BLOCK_KINDS.into_iter();
    let buttons = buttons.map(|kind| add_button(store, kind));
    let buttons = buttons.collect_view();
    view! {
        <div role="group" aria-label="Add a block" class="-ms-2 flex flex-wrap gap-0.5 pt-4">
            {buttons}
        </div>
    }
}

#[component]
fn NoteEditor(store: Store, id: u32) -> impl IntoView {
    let note = Memo::new(move |_| store.with(|notebook| notebook.note(id).cloned()));
    let is_locked =
        Memo::new(move |_| note.with(|note| note.as_ref().is_some_and(|note| note.is_trashed)));
    let title = move || {
        let title = note.with(|note| note.as_ref().map(|note| note.title.clone()));
        title.unwrap_or_default()
    };
    let facts = move || {
        note.with(|note| {
            let note = note.as_ref()?;
            let words = count_of(words_in(note), "word", None);
            Some(format!("Edited {}, {words}", note.edited))
        })
    };
    let blocks = Memo::new(move |_| {
        let ids = note.with(|note| {
            let note = note.as_ref()?;
            let ids = note.blocks.iter().map(|block| block.id);
            Some(ids.collect::<Vec<u32>>())
        });
        ids.unwrap_or_default()
    });
    let press_title = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Enter" {
            event.prevent_default();
            enter_text(store);
        }
    };
    let rename = move |event: ev::Event| {
        let title = event_target_value(&event);
        act(store, |notebook| notebook.rename_note(title));
    };
    let live_tools = move || {
        view! {
            <div class="flex min-w-0 flex-1">
                <FolderMenu store=store id=id />
            </div>
            <LiveTools store=store id=id />
        }
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-1 px-3">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="@4xl:hidden"
                attr:aria-label="Back to the list"
                on_click=move |_: ev::MouseEvent| leave_note(store)
            >
                <ChevronLeftIcon />
            </Button>
            <Show when=move || is_locked.get() fallback=live_tools>
                <p class="text-muted-foreground min-w-0 flex-1 truncate ps-2 text-[13px]">
                    "In the trash"
                </p>
                <TrashTools store=store id=id />
            </Show>
        </header>
        <div class="min-h-0 flex-1 overflow-y-auto">
            <article class="mx-auto flex w-full max-w-2xl flex-col px-10 pt-2 pb-24">
                <input
                    data-note-title="true"
                    type="text"
                    aria-label="Title"
                    placeholder="Untitled note"
                    readonly=move || is_locked.get()
                    class="placeholder:text-muted-foreground w-full min-w-0 bg-transparent text-2xl font-semibold outline-none"
                    prop:value=title
                    on:input=rename
                    on:keydown=press_title
                />
                <p class="text-muted-foreground pt-1 pb-3 text-xs tabular-nums">{facts}</p>
                <Tags store=store id=id is_locked=is_locked />
                <ul class="flex flex-col pt-4">
                    <For
                        each=move || blocks.get()
                        key=|id| *id
                        children=move |id| {
                            view! { <BlockRow store=store id=id is_locked=is_locked /> }
                        }
                    />
                </ul>
                <Show when=move || !is_locked.get()>
                    <AddBlocks store=store />
                </Show>
            </article>
        </div>
    }
}

fn no_note() -> AnyView {
    view! {
        <div class="text-muted-foreground flex flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
            <StickyNoteIcon class="size-6" />
            <p class="text-[13px]">"Pick a note in the list to read it here."</p>
        </div>
    }
    .into_any()
}

fn leave_note(store: Store) {
    act(store, |notebook| notebook.is_reading = false);
    focus_later(
        "[aria-label=\"Notes\"] [aria-current=\"true\"]".to_string(),
        Caret::Kept,
    );
}

#[component]
pub fn Editor(store: Store) -> impl IntoView {
    let open = Memo::new(move |_| store.with(|notebook| notebook.open_note().map(|note| note.id)));
    move || match open.get() {
        Some(id) => view! { <NoteEditor store=store id=id /> }.into_any(),
        None => no_note(),
    }
}
