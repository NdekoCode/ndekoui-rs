pub mod block_row;
pub mod data;
pub mod dom;
pub mod editor;
pub mod folders;
pub mod model;
pub mod note_list;
pub mod store;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::dom::{Caret, focus_later, has_command};
use self::editor::Editor;
use self::folders::Folders;
use self::model::{Doomed, View, first_notebook};
use self::note_list::{NoteList, write_note};
use self::store::{Store, act};

const SHEETS_BELOW_REM: f64 = 56.0;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

const LIST: &str = "bg-foreground/[0.015] min-h-0 w-full shrink-0 @4xl:flex @4xl:w-72";

const READER: &str =
    "bg-card min-h-0 min-w-0 flex-1 flex-col @4xl:flex @4xl:shadow-[-1px_0_0_var(--border)]";

fn shown_when(is_shown: bool) -> &'static str {
    if is_shown {
        return "flex";
    }
    "hidden"
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn doom_title_of(doomed: Option<Doomed>) -> &'static str {
    match doomed {
        Some(Doomed::Trash) => "Empty the trash?",
        _ => "Delete this note for good?",
    }
}

fn doom_action_of(doomed: Option<Doomed>) -> &'static str {
    match doomed {
        Some(Doomed::Trash) => "Empty trash",
        _ => "Delete note",
    }
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "n" => write_note(store),
        "j" => act(store, |notebook| notebook.step(true)),
        "k" => act(store, |notebook| notebook.step(false)),
        "/" => focus_later("[data-note-search]".to_string(), Caret::Kept),
        _ => return false,
    }
    true
}

#[component]
fn DoomDialog(store: Store) -> Element {
    let doomed = store.read().doomed;
    rsx! {
        AlertDialog {
            open: doomed.is_some(),
            on_open_change: move |is_open: bool| {
                if !is_open {
                    act(store, |notebook| notebook.doomed = None);
                }
            },
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { {doom_title_of(doomed)} }
                    AlertDialogDescription { "This cannot be undone. Restore a note first if you may need it again." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep it" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| act(store, |notebook| notebook.delete_doomed()),
                        {doom_action_of(doomed)}
                    }
                }
            }
        }
    }
}

#[component]
pub fn App02() -> Element {
    let store: Store = use_signal(first_notebook);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let is_narrow = narrow.is_narrow();
    let is_nav_shown = is_narrow && store.read().is_nav_open;
    let is_reading = store.read().is_reading;
    let message = store.read().message.clone();

    let press = move |event: KeyboardEvent| {
        let is_asking = store.peek().doomed.is_some();
        let is_ignored = is_asking || has_command(&event);
        if is_ignored {
            return;
        }
        let is_in_trash = store.peek().view == View::Trash;
        let key = event.key().to_string();
        let is_blocked = is_in_trash && key == "n";
        if is_blocked {
            return;
        }
        if press_shortcut(store, &key) {
            event.prevent_default();
        }
    };
    let open_nav = move |()| {
        act(store, |notebook| notebook.is_nav_open = true);
        focus_later("[data-sheet-close=\"folders\"]".to_string(), Caret::Kept);
    };
    let close_nav = move |()| {
        act(store, |notebook| notebook.is_nav_open = false);
        focus_later("[data-sheet-open=\"folders\"]".to_string(), Caret::Kept);
    };

    rsx! {
        div {
            class: ROOT,
            tabindex: "-1",
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: press,
            div { class: "relative flex h-full overflow-hidden",
                div { inert: inert_of(is_nav_shown), class: "flex min-w-0 flex-1",
                    aside { aria_label: "Folders and tags", class: "bg-sidebar hidden w-52 shrink-0 p-3 @4xl:flex",
                        Folders { store }
                    }
                    section { aria_label: "Notes", class: cn(&[LIST, shown_when(!is_reading)]),
                        NoteList { store, on_open_nav: open_nav }
                    }
                    main { class: cn(&[READER, shown_when(is_reading)]),
                        Editor { store }
                    }
                }
                InlineSheet {
                    name: "folders",
                    label: "Folders and tags",
                    close_label: "Close folders and tags",
                    side: InlineSheetSide::Start,
                    is_open: is_nav_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-sidebar gap-1 p-3",
                    on_close: close_nav,
                    if is_narrow {
                        Folders { store }
                    }
                }
                LiveRegion { message }
            }
            DoomDialog { store }
        }
    }
}
