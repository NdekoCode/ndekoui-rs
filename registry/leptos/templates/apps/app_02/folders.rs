use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    FolderIcon, FolderPlusIcon, HashIcon, NoteEditIcon, StickyNoteIcon, TrashIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::{Caret, focus_later, hold_typing};
use super::model::View;
use super::store::{Store, act};

const ROW: &str = "flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&>svg]:size-4 [&>svg]:shrink-0 [&>svg]:text-muted-foreground";

const TAG: &str = "inline-flex h-7 max-w-full cursor-pointer items-center gap-0.5 rounded-full px-2.5 text-xs outline-none transition-[background-color,color,scale] duration-150 active:scale-[0.97] focus-visible:ring-[3px] focus-visible:ring-ring/25 [&>svg]:size-3 [&>svg]:shrink-0";

const FOLDERS_OPENER: &str = "[data-sheet-open=\"folders\"]";

const NAMING_OPENER: &str = "[aria-label=\"New folder\"]:not([inert] *)";

fn row_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground/[0.07] font-medium";
    }
    "hover:bg-foreground/[0.04]"
}

fn tag_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground text-background";
    }
    "bg-foreground/[0.05] text-muted-foreground hover:text-foreground"
}

fn is_view(store: Store, view: &View) -> bool {
    store.with(|notebook| notebook.view == *view)
}

fn show_view(store: Store, view: View) {
    act(store, |notebook| notebook.show(view));
    focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
}

#[component]
fn ViewRow(
    store: Store,
    view: View,
    #[prop(into)] label: String,
    children: Children,
) -> impl IntoView {
    let view = StoredValue::new(view);
    let is_current = Memo::new(move |_| view.with_value(|view| is_view(store, view)));
    let count = move || view.with_value(|view| store.with(|notebook| notebook.count_in(view)));
    let press = move |_| show_view(store, view.get_value());
    view! {
        <li>
            <button
                type="button"
                aria-current=move || is_current.get().then_some("page")
                class=move || cn(&[ROW, row_tone_of(is_current.get())])
                on:click=press
            >
                {children()}
                <span class="min-w-0 flex-1 truncate">{label}</span>
                <span class="text-muted-foreground text-xs font-normal tabular-nums">{count}</span>
            </button>
        </li>
    }
}

#[component]
fn NewFolder(store: Store, is_open: RwSignal<bool>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let problem = RwSignal::new(None::<&'static str>);
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = name.get_untracked();
        let found = store.with_untracked(|notebook| notebook.folder_problem(&typed));
        if found.is_some() {
            problem.set(found);
            return;
        }
        act(store, |notebook| notebook.create_folder(&typed));
        is_open.set(false);
        focus_later(NAMING_OPENER.to_string(), Caret::Kept);
        focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
    };
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            event.stop_propagation();
            is_open.set(false);
            focus_later(NAMING_OPENER.to_string(), Caret::Kept);
        }
    };
    let change = move |text: String| {
        name.set(text);
        problem.set(None);
    };
    let alert = move || {
        let text = problem.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink px-1 text-xs">
                {text}
            </p>
        })
    };
    view! {
        <form on:submit=submit class="flex flex-col gap-1.5 px-1 py-1">
            <Input
                attr:data-new-folder="true"
                attr:aria-label="Folder name"
                attr:aria-invalid=move || problem.get().is_some().to_string()
                attr:placeholder="Folder name, then Enter"
                value=name
                on_value_change=change
                on:keydown=press
            />
            {alert}
        </form>
    }
}

fn tag_button(store: Store, tag: String) -> impl IntoView {
    let label = tag.clone();
    let view = StoredValue::new(View::Tag(tag));
    let is_current = Memo::new(move |_| view.with_value(|view| is_view(store, view)));
    view! {
        <button
            type="button"
            aria-pressed=move || is_current.get().to_string()
            class=move || cn(&[TAG, tag_tone_of(is_current.get())])
            on:click=move |_| show_view(store, view.get_value())
        >
            <HashIcon />
            <span class="truncate">{label}</span>
        </button>
    }
}

#[component]
pub fn Folders(store: Store) -> impl IntoView {
    let is_naming = RwSignal::new(false);
    let folders = Memo::new(move |_| store.with(|notebook| notebook.folders.clone()));
    let tags = Memo::new(move |_| store.with(|notebook| notebook.tags()));
    let start_naming = move |_: ev::MouseEvent| {
        is_naming.set(true);
        focus_later("[data-new-folder]".to_string(), Caret::Kept);
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto">
            <div class="flex h-8 shrink-0 items-center gap-2 px-2">
                <NoteEditIcon class="text-primary-ink size-4.5" />
                <span class="text-sm font-semibold">"Inkwell Row"</span>
            </div>
            <ul class="flex flex-col gap-px">
                <ViewRow store=store view=View::All label="All notes">
                    <StickyNoteIcon />
                </ViewRow>
                <ViewRow store=store view=View::Trash label="Trash">
                    <TrashIcon />
                </ViewRow>
            </ul>
            <nav aria-label="Folders" class="flex flex-col gap-px">
                <div class="flex h-7 items-center justify-between ps-2">
                    <h2 class="text-muted-foreground text-xs font-medium">"Folders"</h2>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="New folder"
                        attr:aria-expanded=move || is_naming.get().to_string()
                        on_click=start_naming
                    >
                        <FolderPlusIcon />
                    </Button>
                </div>
                <Show when=move || is_naming.get()>
                    <NewFolder store=store is_open=is_naming />
                </Show>
                <ul class="flex flex-col gap-px">
                    <For each=move || folders.get() key=|folder| folder.id let:folder>
                        <ViewRow store=store view=View::Folder(folder.id) label=folder.name>
                            <FolderIcon />
                        </ViewRow>
                    </For>
                </ul>
            </nav>
            <Show when=move || tags.with(|tags| !tags.is_empty())>
                <section aria-label="Tags" class="flex flex-col gap-1.5 px-2">
                    <h2 class="text-muted-foreground text-xs font-medium">"Tags"</h2>
                    <div class="flex flex-wrap gap-1">
                        <For
                            each=move || tags.get()
                            key=|tag| tag.clone()
                            children=move |tag| tag_button(store, tag)
                        />
                    </div>
                </section>
            </Show>
        </div>
    }
}
