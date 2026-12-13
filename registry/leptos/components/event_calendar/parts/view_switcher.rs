//! The segmented control that switches the view of the calendar.

use leptos::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::constants::VIEW_OPTIONS;
use super::types::CalendarView;

/// A segmented control whose thumb travels to the chosen view. It takes a
/// row of its own on a narrow calendar and sits in the header row on a wide one.
#[component]
pub fn ViewSwitcher(
    views: Vec<CalendarView>,
    #[prop(into)] value: Signal<CalendarView>,
    #[prop(into)] on_value_change: Callback<CalendarView>,
) -> impl IntoView {
    let change_view = move |next_view: String| {
        if let Some(next_view) = CalendarView::from_name(&next_view) {
            on_value_change.run(next_view);
        }
    };
    let options = VIEW_OPTIONS
        .iter()
        .filter(|option| views.contains(&option.view))
        .collect::<Vec<_>>();
    let tabs = move || {
        options
            .iter()
            .map(|option| {
                let label = option.label;
                let shortcut = option.shortcut;
                let tab_value = option.view.name();
                view! {
                    <TabsTab
                        value=tab_value
                        class="flex-1 px-2 @2xl:flex-none @2xl:px-3"
                        attr:aria-keyshortcuts=shortcut
                    >
                        {label}
                    </TabsTab>
                }
            })
            .collect_view()
    };
    view! {
        <Tabs
            value=Signal::derive(move || value.get().name().to_string())
            on_value_change=change_view
            class="order-last w-full @2xl:order-none @2xl:w-auto"
        >
            <TabsList variant=TabsListVariant::Segmented class="w-full @2xl:w-fit" attr:aria-label="Calendar view">
                {tabs()}
            </TabsList>
        </Tabs>
    }
    .into_any()
}
