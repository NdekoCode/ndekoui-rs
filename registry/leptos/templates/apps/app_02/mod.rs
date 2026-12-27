pub mod block_row;
pub mod data;
pub mod dom;
pub mod editor;
pub mod folders;
pub mod model;
pub mod note_list;
pub mod store;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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
fn DoomDialog(store: Store) -> impl IntoView {
    let doomed = Memo::new(move |_| store.with(|notebook| notebook.doomed));
    let is_open = Signal::derive(move || doomed.get().is_some());
    let change = move |is_open: bool| {
        if !is_open {
            act(store, |notebook| notebook.doomed = None);
        }
    };
    let delete = move |_: ev::MouseEvent| act(store, |notebook| notebook.delete_doomed());
    view! {
        <AlertDialog open=is_open on_open_change=change>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{move || doom_title_of(doomed.get())}</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This cannot be undone. Restore a note first if you may need it again."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep it"</AlertDialogCancel>
                    <AlertDialogAction variant=ButtonVariant::Destructive on_click=delete>
                        {move || doom_action_of(doomed.get())}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn App02() -> impl IntoView {
    let store: Store = RwSignal::new(first_notebook());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let is_nav_open = Memo::new(move |_| store.with(|notebook| notebook.is_nav_open));
    let is_nav_shown = Signal::derive(move || is_narrow.get() && is_nav_open.get());
    let is_reading = Memo::new(move |_| store.with(|notebook| notebook.is_reading));
    let message = Signal::derive(move || store.with(|notebook| notebook.message.clone()));

    let press = move |event: ev::KeyboardEvent| {
        let is_asking = store.with_untracked(|notebook| notebook.doomed.is_some());
        let is_ignored = is_asking || has_command(&event);
        if is_ignored {
            return;
        }
        let is_in_trash = store.with_untracked(|notebook| notebook.view == View::Trash);
        let key = event.key();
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
    let close_nav = Callback::new(move |()| {
        act(store, |notebook| notebook.is_nav_open = false);
        focus_later("[data-sheet-open=\"folders\"]".to_string(), Caret::Kept);
    });

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_nav_shown.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Folders and tags"
                        class="bg-sidebar hidden w-52 shrink-0 p-3 @4xl:flex"
                    >
                        <Folders store=store />
                    </aside>
                    <section
                        aria-label="Notes"
                        class=move || cn(&[LIST, shown_when(!is_reading.get())])
                    >
                        <NoteList store=store on_open_nav=open_nav />
                    </section>
                    <main class=move || cn(&[READER, shown_when(is_reading.get())])>
                        <Editor store=store />
                    </main>
                </div>
                <InlineSheet
                    name="folders"
                    label="Folders and tags"
                    close_label="Close folders and tags"
                    side=InlineSheetSide::Start
                    is_open=is_nav_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar gap-1 p-3"
                    on_close=close_nav
                >
                    <Show when=move || is_narrow.get()>
                        <Folders store=store />
                    </Show>
                </InlineSheet>
                <LiveRegion message=message />
            </div>
            <DoomDialog store=store />
        </div>
    }
}
