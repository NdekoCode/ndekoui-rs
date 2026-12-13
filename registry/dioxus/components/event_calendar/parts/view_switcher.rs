//! The segmented control that switches the view of the calendar.

use dioxus::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::constants::VIEW_OPTIONS;
use super::types::CalendarView;

/// A segmented control whose thumb travels to the chosen view. It takes a
/// row of its own on a narrow calendar and sits in the header row on a wide one.
#[component]
pub fn ViewSwitcher(
    views: Vec<CalendarView>,
    value: CalendarView,
    on_value_change: EventHandler<CalendarView>,
) -> Element {
    let change_view = move |next_view: String| {
        if let Some(next_view) = CalendarView::from_name(&next_view) {
            on_value_change.call(next_view);
        }
    };
    let options = VIEW_OPTIONS
        .iter()
        .filter(|option| views.contains(&option.view))
        .collect::<Vec<_>>();
    rsx! {
        Tabs {
            value: value.name(),
            on_value_change: change_view,
            class: "order-last w-full @2xl:order-none @2xl:w-auto",
            TabsList {
                variant: TabsListVariant::Segmented,
                class: "w-full @2xl:w-fit",
                aria_label: "Calendar view",
                for option in options {
                    TabsTab {
                        key: "{option.view.name()}",
                        value: option.view.name(),
                        class: "flex-1 px-2 @2xl:flex-none @2xl:px-3",
                        aria_keyshortcuts: option.shortcut,
                        "{option.label}"
                    }
                }
            }
        }
    }
}
