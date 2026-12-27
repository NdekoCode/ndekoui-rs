use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, MenuIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::data::TODAY;
use super::dates::{long_date_of, month_title_of, week_start_of};
use super::dom::focus_later;
use super::model::View;
use super::sidebar::start_event;
use super::store::{Store, act};

fn value_of(view: View) -> &'static str {
    match view {
        View::Week => "week",
        View::Day => "day",
    }
}

fn view_from(value: &str) -> View {
    if value == "day" {
        return View::Day;
    }
    View::Week
}

fn title_of(view: View, day: i32) -> String {
    match view {
        View::Day => long_date_of(day),
        View::Week => month_title_of(week_start_of(day)),
    }
}

fn open_nav(store: Store) {
    act(store, |agenda| agenda.is_nav_open = true);
    focus_later("[data-sheet-close=\"calendars\"]");
}

#[component]
pub fn Toolbar(store: Store, is_narrow: bool) -> Element {
    let view = store.read().view;
    let day = store.read().day;
    let mut title = title_of(view, day);
    if is_narrow {
        title = month_title_of(day);
    }
    let segments = vec![Segment::new("week", "Week"), Segment::new("day", "Day")];
    let change = move |value: String| {
        let view = view_from(&value);
        act(store, |agenda| agenda.view = view);
    };
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-1.5 px-3 @4xl:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "@4xl:hidden",
                aria_label: "Open the calendars",
                "data-sheet-open": "calendars",
                onclick: move |_| open_nav(store),
                MenuIcon {}
            }
            h1 { class: "min-w-0 flex-1 truncate text-base font-semibold tabular-nums", "{title}" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| act(store, |agenda| agenda.go_to(TODAY)),
                "Today"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Earlier",
                onclick: move |_| act(store, |agenda| agenda.step(false)),
                ChevronLeftIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Later",
                onclick: move |_| act(store, |agenda| agenda.step(true)),
                ChevronRightIcon {}
            }
            Segments {
                label: "Calendar view",
                value: value_of(view),
                segments,
                on_value_change: change,
                class: "@max-4xl:hidden",
            }
            Button {
                size: ButtonSize::IconSm,
                class: "@4xl:hidden",
                aria_label: "New event",
                onclick: move |_| start_event(store),
                PlusIcon {}
            }
        }
    }
}
