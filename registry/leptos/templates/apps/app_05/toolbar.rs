use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, MenuIcon, PlusIcon};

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
pub fn Toolbar(store: Store, #[prop(into)] is_narrow: Signal<bool>) -> impl IntoView {
    let title = move || {
        let (view, day) = store.with(|agenda| (agenda.view, agenda.day));
        if is_narrow.get() {
            return month_title_of(day);
        }
        title_of(view, day)
    };
    let value = Signal::derive(move || {
        let view = store.with(|agenda| agenda.view);
        value_of(view).to_string()
    });
    let segments = vec![Segment::new("week", "Week"), Segment::new("day", "Day")];
    let change = move |value: String| {
        let view = view_from(&value);
        act(store, |agenda| agenda.view = view);
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-1.5 px-3 @4xl:px-4">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="@4xl:hidden"
                attr:aria-label="Open the calendars"
                attr:data-sheet-open="calendars"
                on_click=move |_: ev::MouseEvent| open_nav(store)
            >
                <MenuIcon />
            </Button>
            <h1 class="min-w-0 flex-1 truncate text-base font-semibold tabular-nums">{title}</h1>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_: ev::MouseEvent| act(store, |agenda| agenda.go_to(TODAY))
            >
                "Today"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Earlier"
                on_click=move |_: ev::MouseEvent| act(store, |agenda| agenda.step(false))
            >
                <ChevronLeftIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Later"
                on_click=move |_: ev::MouseEvent| act(store, |agenda| agenda.step(true))
            >
                <ChevronRightIcon />
            </Button>
            <Segments
                label="Calendar view"
                value=value
                segments=segments
                on_value_change=change
                class="@max-4xl:hidden"
            />
            <Button
                size=ButtonSize::IconSm
                class="@4xl:hidden"
                attr:aria-label="New event"
                on_click=move |_: ev::MouseEvent| start_event(store)
            >
                <PlusIcon />
            </Button>
        </header>
    }
}
