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

use dioxus::prelude::*;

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

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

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
pub fn App05() -> Element {
    let store: Store = use_signal(first_agenda);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let is_narrow = narrow.is_narrow();
    let is_nav_shown = is_narrow && store.read().is_nav_open;
    let message = store.read().message.clone();

    let press = move |event: KeyboardEvent| {
        let is_ignored = has_command(&event) || store.peek().is_writing;
        if is_ignored {
            return;
        }
        if press_shortcut(store, &event.key().to_string()) {
            event.prevent_default();
        }
    };
    let close_nav = move |()| {
        act(store, |agenda| agenda.is_nav_open = false);
        focus_later("[data-sheet-open=\"calendars\"]");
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
                    aside {
                        aria_label: "Calendars",
                        class: "bg-sidebar flex w-60 shrink-0 p-3 @max-4xl:hidden",
                        Sidebar { store }
                    }
                    main { class: "flex min-w-0 flex-1 flex-col",
                        Toolbar { store, is_narrow }
                        if is_narrow {
                            DayAgenda { store }
                        } else {
                            TimeGrid { store }
                        }
                    }
                }
                InlineSheet {
                    name: "calendars",
                    label: "Calendars",
                    close_label: "Close the calendars",
                    side: InlineSheetSide::Start,
                    is_open: is_nav_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-sidebar gap-1 p-3",
                    on_close: close_nav,
                    if is_narrow {
                        Sidebar { store }
                    }
                }
                LiveRegion { message }
            }
            EventForm { store }
        }
    }
}
