use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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

fn show_view(store: Store, view: View) {
    act(store, |notebook| notebook.show(view));
    focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
}

#[component]
fn ViewRow(store: Store, view: View, #[props(into)] label: String, children: Element) -> Element {
    let is_current = store.read().view == view;
    let count = store.read().count_in(&view);
    let press = move |_| show_view(store, view.clone());
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": is_current.then_some("page"),
                class: cn(&[ROW, row_tone_of(is_current)]),
                onclick: press,
                {children}
                span { class: "min-w-0 flex-1 truncate", "{label}" }
                span { class: "text-muted-foreground text-xs font-normal tabular-nums", "{count}" }
            }
        }
    }
}

#[component]
fn NewFolder(store: Store, mut is_open: Signal<bool>) -> Element {
    let mut name = use_signal(String::new);
    let mut problem = use_signal(|| None::<&'static str>);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let found = store.peek().folder_problem(&name.peek());
        if found.is_some() {
            problem.set(found);
            return;
        }
        act(store, |notebook| notebook.create_folder(&name.peek()));
        is_open.set(false);
        focus_later(NAMING_OPENER.to_string(), Caret::Kept);
        focus_later(FOLDERS_OPENER.to_string(), Caret::Kept);
    };
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            event.stop_propagation();
            is_open.set(false);
            focus_later(NAMING_OPENER.to_string(), Caret::Kept);
        }
    };
    let change = move |text: String| {
        name.set(text);
        problem.set(None);
    };
    rsx! {
        form { onsubmit: submit, class: "flex flex-col gap-1.5 px-1 py-1",
            Input {
                "data-new-folder": "true",
                aria_label: "Folder name",
                aria_invalid: "{problem().is_some()}",
                placeholder: "Folder name, then Enter",
                value: name(),
                on_value_change: change,
                onkeydown: press,
            }
            if let Some(text) = problem() {
                p { role: "alert", class: "text-destructive-ink px-1 text-xs", "{text}" }
            }
        }
    }
}

#[component]
pub fn Folders(store: Store) -> Element {
    let mut is_naming = use_signal(|| false);
    let folders = store.read().folders.clone();
    let tags = store.read().tags();
    let view = store.read().view.clone();
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto",
            div { class: "flex h-8 shrink-0 items-center gap-2 px-2",
                NoteEditIcon { class: "text-primary-ink size-4.5" }
                span { class: "text-sm font-semibold", "Inkwell Row" }
            }
            ul { class: "flex flex-col gap-px",
                ViewRow { store, view: View::All, label: "All notes", StickyNoteIcon {} }
                ViewRow { store, view: View::Trash, label: "Trash", TrashIcon {} }
            }
            nav { aria_label: "Folders", class: "flex flex-col gap-px",
                div { class: "flex h-7 items-center justify-between ps-2",
                    h2 { class: "text-muted-foreground text-xs font-medium", "Folders" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "New folder",
                        aria_expanded: "{is_naming}",
                        onclick: move |_| {
                            is_naming.set(true);
                            focus_later("[data-new-folder]".to_string(), Caret::Kept);
                        },
                        FolderPlusIcon {}
                    }
                }
                if is_naming() {
                    NewFolder { store, is_open: is_naming }
                }
                ul { class: "flex flex-col gap-px",
                    for folder in folders {
                        ViewRow {
                            key: "{folder.id}",
                            store,
                            view: View::Folder(folder.id),
                            label: folder.name,
                            FolderIcon {}
                        }
                    }
                }
            }
            if !tags.is_empty() {
                section { aria_label: "Tags", class: "flex flex-col gap-1.5 px-2",
                    h2 { class: "text-muted-foreground text-xs font-medium", "Tags" }
                    div { class: "flex flex-wrap gap-1",
                        for tag in tags {
                            button {
                                key: "{tag}",
                                r#type: "button",
                                "aria-pressed": "{view == View::Tag(tag.clone())}",
                                class: cn(&[TAG, tag_tone_of(view == View::Tag(tag.clone()))]),
                                onclick: {
                                    let tag = tag.clone();
                                    move |_| show_view(store, View::Tag(tag.clone()))
                                },
                                HashIcon {}
                                span { class: "truncate", "{tag}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
