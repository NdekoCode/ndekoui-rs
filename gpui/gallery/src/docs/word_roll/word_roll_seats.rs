use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PRICE_PER_SEAT: u32 = 18;

const MIN_SEATS: u32 = 1;

const MAX_SEATS: u32 = 40;

const OPENING_SEATS: u32 = 3;

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn seats_label_of(seats: u32) -> String {
    if seats == 1 {
        return "for 1 seat".to_string();
    }
    format!("for {seats} seats")
}

fn more_seats_of(seats: u32) -> u32 {
    let next = seats + 1;
    next.min(MAX_SEATS)
}

fn fewer_seats_of(seats: u32) -> u32 {
    let next = seats.saturating_sub(1);
    next.max(MIN_SEATS)
}

fn total_of(seats: u32) -> f64 {
    let total = seats * PRICE_PER_SEAT;
    f64::from(total)
}

pub struct WordRollSeats {
    key: Key,
}

component!(WordRollSeats);
ndekoui_gpui::default_new!(WordRollSeats);

#[allow(dead_code)]
impl WordRollSeats {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRollSeats {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seats = use_signal(window, cx, || OPENING_SEATS);
        let shown_seats = seats();
        let total = total_of(shown_seats);
        let seats_label = seats_label_of(shown_seats);
        let seats_value = f64::from(shown_seats);
        let cannot_remove_seat = shown_seats <= MIN_SEATS;
        let cannot_add_seat = shown_seats >= MAX_SEATS;

        let remove_seat = move |_| {
            let fewer = fewer_seats_of(seats());
            seats.set(fewer);
        };

        let add_seat = move |_| {
            let more = more_seats_of(seats());
            seats.set(more);
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Seats"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .role(Role::Group)
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(cannot_remove_seat)
                                    .focusable_when_disabled(true)
                                    .on_click(remove_seat)
                                    .aria_label("Remove a seat")
                                    .child(MinusIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(cannot_add_seat)
                                    .focusable_when_disabled(true)
                                    .on_click(add_seat)
                                    .aria_label("Add a seat")
                                    .child(PlusIcon::new()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .px_3()
                            .py_2p5(),
                    )
                    .role(Role::Status)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Per month"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .gap_1p5()
                                    .text_sm()
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(Look::new().font_weight(FontWeight::SEMIBOLD))
                                    .value(total)
                                    .format(PRICE_FORMAT),
                            )
                            .child(
                                WordRoll::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .text(seats_label)
                                    .value(seats_value),
                            ),
                    ),
            )
    }
}
