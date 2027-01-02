use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, MenuIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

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

pub struct Toolbar {
    key: Key,
    store: Store,
    is_narrow: bool,
}

component!(Toolbar);

#[allow(dead_code)]
impl Toolbar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            is_narrow: false,
        }
    }

    pub fn is_narrow(mut self, is_narrow: bool) -> Self {
        self.is_narrow = is_narrow;
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, is_narrow, ..
        } = self;

        let view = store.read().view;
        let day = store.read().day;
        let mut title = title_of(view, day);
        if is_narrow {
            title = month_title_of(day);
        }
        let segments = vec![Segment::new("week", "Week"), Segment::new("day", "Day")];
        let change = {
            let store = store.clone();
            move |value: String| {
                let view = view_from(&value);
                act(store, |agenda| agenda.view = view);
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_1p5()
                    .px_3()
                    .at_container(px(896.0), |look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Open the calendars")
                    .data("sheet-open=calendars", true)
                    .on_click({
                        let store = store.clone();
                        move |_| open_nav(store)
                    })
                    .child(MenuIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child(title),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |agenda| agenda.go_to(TODAY))
                    })
                    .child("Today"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Earlier")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |agenda| agenda.step(false))
                    })
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Later")
                    .on_click({
                        let store = store.clone();
                        move |_| act(store, |agenda| agenda.step(true))
                    })
                    .child(ChevronRightIcon::new()),
            )
            .child(
                Segments::new()
                    .look(Look::new().below_container(px(896.0), |look| look.hidden()))
                    .label("Calendar view")
                    .value(value_of(view))
                    .segments(segments)
                    .on_value_change(change),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .size(ButtonSize::IconSm)
                    .aria_label("New event")
                    .on_click(move |_| start_event(store))
                    .child(PlusIcon::new()),
            )
    }
}
