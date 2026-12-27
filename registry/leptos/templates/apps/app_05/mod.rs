pub mod data;
pub mod dates;
pub mod day_agenda;
pub mod dom;
pub mod event_block;
pub mod event_details;
pub mod event_form;
pub mod model;
pub mod sidebar;
pub mod store;
pub mod time_grid;
pub mod toolbar;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::data::TODAY;
use self::day_agenda::DayAgenda;
use self::dom::{focus_later, has_command};
use self::event_form::EventForm;
use self::model::{View, first_agenda};
use self::sidebar::{Sidebar, start_event};
use self::store::{Store, act};
use self::time_grid::TimeGrid;
use self::toolbar::Toolbar;

const SHEETS_BELOW_REM: f64 = 56.0;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "n" => start_event(store),
        "t" => act(store, |agenda| agenda.go_to(TODAY)),
        "j" => act(store, |agenda| agenda.step(true)),
        "k" => act(store, |agenda| agenda.step(false)),
        "w" => act(store, |agenda| agenda.view = View::Week),
        "d" => act(store, |agenda| agenda.view = View::Day),
        _ => return false,
    }
    true
}

#[component]
pub fn App05() -> impl IntoView {
    let store: Store = RwSignal::new(first_agenda());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let is_nav_shown = Memo::new(move |_| {
        let is_open = store.with(|agenda| agenda.is_nav_open);
        is_open && is_narrow.get()
    });
    let message = Signal::derive(move || store.with(|agenda| agenda.message.clone()));

    let press = move |event: ev::KeyboardEvent| {
        let is_writing = store.with_untracked(|agenda| agenda.is_writing);
        let is_ignored = has_command(&event) || is_writing;
        if is_ignored {
            return;
        }
        if press_shortcut(store, &event.key()) {
            event.prevent_default();
        }
    };
    let close_nav = Callback::new(move |()| {
        act(store, |agenda| agenda.is_nav_open = false);
        focus_later("[data-sheet-open=\"calendars\"]");
    });
    let grid = move || view! { <TimeGrid store=store /> };

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_nav_shown.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Calendars"
                        class="bg-sidebar flex w-60 shrink-0 p-3 @max-4xl:hidden"
                    >
                        <Sidebar store=store />
                    </aside>
                    <main class="flex min-w-0 flex-1 flex-col">
                        <Toolbar store=store is_narrow=is_narrow />
                        <Show when=move || is_narrow.get() fallback=grid>
                            <DayAgenda store=store />
                        </Show>
                    </main>
                </div>
                <InlineSheet
                    name="calendars"
                    label="Calendars"
                    close_label="Close the calendars"
                    side=InlineSheetSide::Start
                    is_open=is_nav_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar gap-1 p-3"
                    on_close=close_nav
                >
                    <Show when=move || is_narrow.get()>
                        <Sidebar store=store />
                    </Show>
                </InlineSheet>
                <LiveRegion message=message />
            </div>
            <EventForm store=store />
        </div>
    }
}
