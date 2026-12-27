pub mod data;
pub mod dom;
pub mod file_item;
pub mod file_list;
pub mod model;
pub mod move_dialog;
pub mod parts;
pub mod preview;
pub mod sidebar;
pub mod store;
pub mod toolbar;
pub mod uploads;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::dom::{focus_later, has_command};
use self::file_item::start_renaming;
use self::file_list::FileList;
use self::model::{Look, first_cabinet};
use self::move_dialog::MoveDialog;
use self::parts::delete_selected;
use self::preview::Preview;
use self::sidebar::Sidebar;
use self::store::{Store, act};
use self::toolbar::{Toolbar, add_folder};
use self::uploads::Uploads;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 160;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "/" => focus_later("[data-file-search]".to_string()),
        "n" => add_folder(store),
        "u" => act(store, |cabinet| cabinet.start_upload()),
        "g" => act(store, |cabinet| cabinet.look = Look::Grid),
        "l" => act(store, |cabinet| cabinet.look = Look::List),
        "F2" => start_renaming(store),
        "Delete" | "Backspace" => delete_selected(store),
        _ => return false,
    }
    true
}

fn press_with_modifier(store: Store, key: &str, is_command: bool) -> bool {
    match (key, is_command) {
        ("a", true) => act(store, |cabinet| cabinet.select_all()),
        ("ArrowUp", _) => act(store, |cabinet| cabinet.go_up()),
        _ => return false,
    }
    true
}

#[component]
pub fn App07() -> impl IntoView {
    let store: Store = RwSignal::new(first_cabinet());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let is_uploading = Memo::new(move |_| store.with(|cabinet| !cabinet.uploads.is_empty()));
    let is_nav_shown = Memo::new(move |_| {
        let is_open = store.with(|cabinet| cabinet.is_nav_open);
        is_open && is_narrow.get()
    });
    let is_preview_shown = Memo::new(move |_| {
        let is_open = store.with(|cabinet| cabinet.is_preview_open);
        is_open && is_narrow.get()
    });
    let is_covered = move || is_nav_shown.get() || is_preview_shown.get();
    let message = Signal::derive(move || store.with(|cabinet| cabinet.message.clone()));

    Effect::new(move |_| {
        if !is_uploading.get() {
            return;
        }
        let beat = move || act(store, |cabinet| cabinet.tick());
        let timer = start_interval(beat, TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let press = move |event: ev::KeyboardEvent| {
        if store.with_untracked(|cabinet| cabinet.is_moving) {
            return;
        }
        let key = event.key();
        let is_command = has_command(&event);
        let has_modifier = is_command || event.alt_key();
        let is_done = match has_modifier {
            true => press_with_modifier(store, &key, is_command),
            false => press_shortcut(store, &key),
        };
        if is_done {
            event.prevent_default();
        }
    };
    let close_nav = Callback::new(move |()| {
        act(store, |cabinet| cabinet.is_nav_open = false);
        focus_later("[data-sheet-open=\"folders\"]".to_string());
    });
    let close_preview = Callback::new(move |()| {
        act(store, |cabinet| cabinet.is_preview_open = false);
        focus_later("[data-file][aria-pressed=\"true\"]".to_string());
    });

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=is_covered class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Places"
                        class="bg-sidebar flex w-56 shrink-0 p-2 @max-4xl:hidden"
                    >
                        <Sidebar store=store />
                    </aside>
                    <main class="relative flex min-w-0 flex-1 flex-col">
                        <Toolbar store=store />
                        <FileList store=store is_narrow=is_narrow />
                        <Uploads store=store />
                    </main>
                    <aside
                        aria-label="Preview"
                        class="bg-foreground/[0.015] flex w-60 shrink-0 p-3 @max-4xl:hidden @6xl:w-72"
                    >
                        <Preview store=store />
                    </aside>
                </div>
                <InlineSheet
                    name="folders"
                    label="Folders"
                    close_label="Close the folders"
                    side=InlineSheetSide::Start
                    is_open=is_nav_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar gap-1 p-2"
                    on_close=close_nav
                >
                    <Show when=move || is_narrow.get()>
                        <Sidebar store=store />
                    </Show>
                </InlineSheet>
                <InlineSheet
                    name="preview"
                    label="Preview"
                    close_label="Close the preview"
                    side=InlineSheetSide::Bottom
                    is_open=is_preview_shown
                    class="@4xl:hidden"
                    panel_class="max-h-[85%] p-3"
                    on_close=close_preview
                >
                    <Show when=move || is_narrow.get()>
                        <Preview store=store />
                    </Show>
                </InlineSheet>
                <LiveRegion message=message />
            </div>
            <MoveDialog store=store />
        </div>
    }
}
