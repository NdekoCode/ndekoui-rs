use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, LoaderIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::letter_tile::LetterTile;
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

use super::ask::{guest_names_of, request_line_of};
use super::data::{EXAMPLES, day_of, time_range_of};
use super::find::{Slot, Suggestion};
use super::session::{Booking, Search, SearchStatus, UNDO_MS, calendars_word_of, slot_line_of};

const UNDO_SECONDS: f64 = UNDO_MS as f64 / 1000.0;

const ARRIVAL_DELAY: [fn() -> Look; 3] = [
    || Look::new().transition_delay(0),
    || Look::new().transition_delay(75),
    || Look::new().transition_delay(150),
];

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_2()
        .transition(Moves::COLORS | Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn example_look() -> Look {
    Look::new()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_tone_of(is_hot: bool) -> Look {
    if is_hot {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new()
}

fn arrival_delay_of(rank: usize) -> Look {
    let index = rank.saturating_sub(1);
    let delay = ARRIVAL_DELAY.get(index).copied();
    (delay.unwrap_or(Look::new))()
}

fn book_variant_of(rank: usize) -> ButtonVariant {
    if rank == 1 {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn slot_label_of(slot: &Slot) -> String {
    let day = day_of(slot.day);
    let range = time_range_of(slot.start, slot.end);
    format!("{} {}, {range}", day.label, day.date)
}

fn is_book_pressed(pressed: Option<&'static str>, rank: usize) -> bool {
    let press_key = format!("book-{rank}");
    pressed == Some(press_key.as_str())
}

struct Examples {
    key: Key,
    on_example: EventHandler<&'static str>,
}

component!(Examples);

impl Examples {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_example: Callback::new(|_| {}),
        }
    }

    pub fn on_example(mut self, on_example: impl Fn(&'static str) + 'static) -> Self {
        self.on_example = Callback::new(on_example);
        self
    }
}

impl RenderOnce for Examples {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_example, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Ask in your own words, or start from one of these"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(EXAMPLES.into_iter().map(|example| {
                        div().id(example).child(
                            html::button()
                                .look(example_look())
                                .on_click({
                                    let on_example = on_example.clone();
                                    move |_| on_example.call(example)
                                })
                                .child(example),
                        )
                    })),
            )
    }
}

struct SuggestionRow {
    key: Key,
    suggestion: Suggestion,
    is_hot: bool,
    is_pressed: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
}

component!(SuggestionRow);

impl SuggestionRow {
    #[track_caller]
    pub fn new(suggestion: Suggestion) -> Self {
        Self {
            key: Key::here(),
            suggestion,
            is_hot: false,
            is_pressed: false,
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
        }
    }

    pub fn is_hot(mut self, is_hot: bool) -> Self {
        self.is_hot = is_hot;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }
}

impl RenderOnce for SuggestionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            suggestion,
            is_hot,
            is_pressed,
            on_hover,
            on_book,
            ..
        } = self;

        let rank = suggestion.rank;
        let own_row_look = cn([row_look(), arrival_delay_of(rank), row_tone_of(is_hot)]);
        let label = slot_label_of(&suggestion.slot);
        let line = slot_line_of(&suggestion.slot);
        let book_look = pressed_solid_of(is_pressed);
        html::tag()
            .look(own_row_look)
            .on_pointer_enter({
                let on_hover = on_hover.clone();
                let rank = rank.clone();
                move |_| on_hover.call(Some(rank))
            })
            .on_pointer_leave({
                let on_hover = on_hover.clone();
                move |_| on_hover.call(None)
            })
            .child(LetterTile::new().initial(rank.to_string()))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(suggestion.reason.clone()),
                    ),
            )
            .child(
                Button::new()
                    .look(book_look)
                    .r#type("button")
                    .size(ButtonSize::Sm)
                    .variant(book_variant_of(rank))
                    .data(format!("book={rank}"), true)
                    .aria_label(format!("Book {line}"))
                    .on_click({
                        let rank = rank.clone();
                        move |_| on_book.call(rank)
                    })
                    .on_focus({
                        let on_hover = on_hover.clone();
                        move |_| on_hover.call(Some(rank))
                    })
                    .on_blur(move |_| on_hover.call(None))
                    .child("Book"),
            )
    }
}

struct Booked {
    key: Key,
    booking: Booking,
    on_undo: EventHandler<()>,
}

component!(Booked);

impl Booked {
    #[track_caller]
    pub fn new(booking: Booking) -> Self {
        Self {
            key: Key::here(),
            booking,
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for Booked {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            booking, on_undo, ..
        } = self;

        let guests = guest_names_of(&booking.attendees);
        let label = slot_label_of(&booking.slot);
        div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        CircleCheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(format!("Booked {label}")),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(format!("With {guests}, on every calendar")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().pl_6())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .data("undo", true)
                            .data(format!("undo={}", booking.id), true)
                            .on_click(move |_| on_undo.call(()))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .size_5()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center(),
                                    )
                                    .child(
                                        TimerRing::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .motion_reduce(|look| look.hidden()),
                                            )
                                            .size(TimerRingSize::Around)
                                            .share(0.0)
                                            .from(1.0)
                                            .seconds(UNDO_SECONDS),
                                    )
                                    .child(UndoIcon::new().look(Look::new().size_2p5())),
                            )
                            .child("Undo"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .child("for 5 seconds"),
                    ),
            )
    }
}

pub struct SuggestionPanel {
    key: Key,
    search: Option<Search>,
    hot: Option<usize>,
    booking: Option<Booking>,
    pressed: Option<&'static str>,
    on_example: EventHandler<&'static str>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
    on_undo: EventHandler<()>,
    on_clear: EventHandler<()>,
}

roots!(SuggestionPanel);
ndekoui_gpui::default_new!(SuggestionPanel);

#[allow(dead_code)]
impl SuggestionPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            search: None,
            hot: None,
            booking: None,
            pressed: None,
            on_example: Callback::new(|_| {}),
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn search(mut self, search: Option<Search>) -> Self {
        self.search = search;
        self
    }

    pub fn hot(mut self, hot: Option<usize>) -> Self {
        self.hot = hot;
        self
    }

    pub fn booking(mut self, booking: Option<Booking>) -> Self {
        self.booking = booking;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_example(mut self, on_example: impl Fn(&'static str) + 'static) -> Self {
        self.on_example = Callback::new(on_example);
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderRoots for SuggestionPanel {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            search,
            hot,
            booking,
            pressed,
            on_example,
            on_hover,
            on_book,
            on_undo,
            on_clear,
            ..
        } = self;

        let Some(search) = search else {
            return Roots::new()
                .child(Examples::new().on_example(move |event| on_example.call(event)));
        };
        let request_line = request_line_of(&search.request);
        if search.status == SearchStatus::Shading {
            let calendars = calendars_word_of(search.request.attendees.len());
            return Roots::new().child(
                div()
                    .look(Look::new().flex().flex_col().gap_1().px_2p5().py_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                LoaderIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .animate(Animation::Spin),
                                ),
                            )
                            .child(format!("Checking {calendars}")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pl_6()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(request_line),
                    ),
            );
        }
        if search.status == SearchStatus::Booked {
            return Roots::new().children(booking.into_iter().map(|booked| {
                Booked::new(booked.clone()).key(booked.id.clone()).on_undo({
                    let on_undo = on_undo.clone();
                    move |event| on_undo.call(event)
                })
            }));
        }
        let rows: Vec<(usize, bool, bool, Suggestion)> = search
            .suggestions
            .into_iter()
            .map(|suggestion| {
                let rank = suggestion.rank;
                let is_hot = hot == Some(rank);
                let is_pressed = is_book_pressed(pressed, rank);
                (rank, is_hot, is_pressed, suggestion)
            })
            .collect();
        Roots::new().child(
            div()
                .look(Look::new().flex().flex_col().gap_1p5())
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_2().pl_2p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(request_line),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_clear.call(()))
                                .child("Clear"),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_0p5())
                        .role(Role::List)
                        .aria_label("Times found")
                        .children(rows.into_iter().map(
                            |(rank, is_hot, is_pressed, suggestion)| {
                                SuggestionRow::new(suggestion)
                                    .key(rank)
                                    .is_hot(is_hot)
                                    .is_pressed(is_pressed)
                                    .on_hover({
                                        let on_hover = on_hover.clone();
                                        move |event| on_hover.call(event)
                                    })
                                    .on_book({
                                        let on_book = on_book.clone();
                                        move |event| on_book.call(event)
                                    })
                            },
                        )),
                ),
        )
    }
}
