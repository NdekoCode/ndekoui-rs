use gpui::{Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio, RadioGroup};
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::data::CALENDARS;
use super::dates::long_date_of;
use super::dom::hold_typing;
use super::model::Draft;
use super::store::{Store, act};
use super::time_grid::calendar_dot_of;

fn label_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .when_data("checked", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
}

fn heading_of(draft: &Draft) -> &'static str {
    match draft.id {
        Some(_) => "Edit event",
        None => "New event",
    }
}

struct Problem {
    key: Key,
    text: Option<&'static str>,
}

component!(Problem);

impl Problem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: None,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = Some(text);
        self
    }
}

impl RenderOnce for Problem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        if let Some(text) = text {
            div()
                .look(
                    Look::new()
                        .text_color(theme().destructive_ink)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .role(Role::Alert)
                .child(text)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct DayField {
    key: Key,
    store: Store,
    day: i32,
}

component!(DayField);

impl DayField {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            day: 0,
        }
    }

    pub fn day(mut self, day: i32) -> Self {
        self.day = day;
        self
    }
}

impl RenderOnce for DayField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, day, .. } = self;

        let step = move |by: i32| {
            act(store, |agenda| agenda.change_draft(|draft| draft.day += by));
        };
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .role(Role::Group)
            .aria_label("Day")
            .child(div().look(label_look()).child("Day"))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .h_9()
                            .items_center()
                            .justify_between()
                            .rounded(theme().radius_md)
                            .px_0p5(),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("One day earlier")
                            .on_click({
                                let step = step.clone();
                                move |_| step(-1)
                            })
                            .child(ChevronLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().truncate().text_size(px(13.0)).tabular())
                            .child(long_date_of(day)),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("One day later")
                            .on_click(move |_| step(1))
                            .child(ChevronRightIcon::new()),
                    ),
            )
    }
}

struct CalendarField {
    key: Key,
    store: Store,
    chosen: usize,
}

component!(CalendarField);

impl CalendarField {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            chosen: 0,
        }
    }

    pub fn chosen(mut self, chosen: usize) -> Self {
        self.chosen = chosen;
        self
    }
}

impl RenderOnce for CalendarField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, chosen, .. } = self;

        let choose = move |name: String| {
            let found = CALENDARS.iter().position(|calendar| calendar.name == name);
            let Some(index) = found else {
                return;
            };
            act(store, |agenda| {
                agenda.change_draft(|draft| draft.calendar = index)
            });
        };
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(cn([label_look(), Look::new().mb_1p5()]))
                    .child("Calendar"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .aria_label("Calendar")
                    .value(CALENDARS[chosen].name)
                    .on_value_change(choose)
                    .children(CALENDARS.iter().enumerate().map(|(index, calendar)| {
                        Radio::new()
                            .key(calendar.name)
                            .look(choice_look())
                            .value(calendar.name)
                            .aria_label(calendar.name)
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().size_2().rounded_full(),
                                        calendar_dot_of(index),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(calendar.name)
                    })),
            )
    }
}

struct Fields {
    key: Key,
    store: Store,
    draft: Draft,
}

component!(Fields);

impl Fields {
    #[track_caller]
    pub fn new(store: Store, draft: Draft) -> Self {
        Self {
            key: Key::here(),
            store,
            draft,
        }
    }
}

impl RenderOnce for Fields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, draft, .. } = self;

        let title_problem = draft.title_problem().filter(|_| draft.has_tried);
        let time_problem = draft.time_problem().filter(|_| draft.has_tried);
        let submit = {
            let store = store.clone();
            move |_: FormEvent| {
                prevent_default();
                act(store, |agenda| {
                    agenda.save();
                });
            }
        };
        let write = {
            let store = store.clone();
            move |change: fn(&mut Draft, String), text: String| {
                act(store, |agenda| {
                    agenda.change_draft(|draft| change(draft, text))
                });
            }
        };
        control::form(
            submit,
            html::tag()
                .look(Look::new().flex().flex_col().gap_4())
                .on_key_down(move |event| hold_typing(&event))
                .child(
                    html::label()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(div().look(label_look()).child("Title"))
                        .child(
                            Input::new()
                                .data("event-title", true)
                                .aria_invalid(title_problem.is_some())
                                .placeholder("What is happening?")
                                .value(draft.title.clone())
                                .on_value_change({
                                    let write = write.clone();
                                    move |text: String| {
                                        write(|draft, text| draft.title = text, text)
                                    }
                                }),
                        )
                        .child(
                            Problem::new()
                                .when_some(title_problem, |parent, text| parent.text(text)),
                        ),
                )
                .child(DayField::new(store).day(draft.day))
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div()
                                .look(Look::new().grid().grid_cols(2).gap_3())
                                .child(
                                    html::label()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(div().look(label_look()).child("Starts"))
                                        .child(
                                            Input::new()
                                                .r#type("time")
                                                .aria_invalid(time_problem.is_some())
                                                .value(draft.start.clone())
                                                .on_value_change({
                                                    let write = write.clone();
                                                    move |text: String| {
                                                        write(
                                                            |draft, text| draft.start = text,
                                                            text,
                                                        )
                                                    }
                                                }),
                                        ),
                                )
                                .child(
                                    html::label()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(div().look(label_look()).child("Ends"))
                                        .child(
                                            Input::new()
                                                .r#type("time")
                                                .aria_invalid(time_problem.is_some())
                                                .value(draft.end.clone())
                                                .on_value_change({
                                                    let write = write.clone();
                                                    move |text: String| {
                                                        write(|draft, text| draft.end = text, text)
                                                    }
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            Problem::new()
                                .when_some(time_problem, |parent, text| parent.text(text)),
                        ),
                )
                .child(
                    html::label()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(div().look(label_look()).child("Place"))
                        .child(
                            Input::new()
                                .placeholder("Room, address or call")
                                .value(draft.place.clone())
                                .on_value_change(move |text: String| {
                                    write(|draft, text| draft.place = text, text)
                                }),
                        ),
                )
                .child(CalendarField::new(store).chosen(draft.calendar))
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_2().pt_1())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| act(store, |agenda| agenda.is_writing = false))
                                .child("Cancel"),
                        )
                        .child(Button::new().r#type("submit").child("Save event")),
                ),
        )
    }
}

pub struct EventForm {
    key: Key,
    store: Store,
}

component!(EventForm);

#[allow(dead_code)]
impl EventForm {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for EventForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let is_open = store.read().is_writing;
        let Some(draft) = store.read().draft.clone() else {
            return Empty.into_any_element();
        };
        Dialog::new()
            .open(is_open)
            .on_open_change({
                let store = store.clone();
                move |is_open: bool| act(store, |agenda| agenda.is_writing = is_open)
            })
            .child(
                DialogContent::new()
                    .look(Look::new().sm(|look| look.max_w(rems(28.0))))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child(heading_of(&draft)))
                                    .child(
                                        DialogDescription::new()
                                            .child("The day runs from 07:00 to 21:00."),
                                    ),
                            )
                            .child(Fields::new(store, draft)),
                    ),
            )
            .into_any_element()
    }
}
