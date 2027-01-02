use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MIN_SEATS: u32 = 1;

const MAX_SEATS: u32 = 120;

const OPENING_SEATS: u32 = 9;

fn seats_label_of(seats: u32) -> String {
    if seats == 1 {
        return "1 seat on the Studio plan".to_string();
    }
    format!("{seats} seats on the Studio plan")
}

fn fewer_seats_of(seats: u32) -> u32 {
    let fewer = seats.saturating_sub(1);
    fewer.max(MIN_SEATS)
}

fn more_seats_of(seats: u32) -> u32 {
    let more = seats + 1;
    more.min(MAX_SEATS)
}

pub struct MotionNumberCounter {
    key: Key,
}

component!(MotionNumberCounter);
ndekoui_gpui::default_new!(MotionNumberCounter);

#[allow(dead_code)]
impl MotionNumberCounter {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MotionNumberCounter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seats = use_signal(window, cx, || OPENING_SEATS);
        let shown_seats = seats();
        let value = f64::from(shown_seats);
        let is_at_minimum = shown_seats <= MIN_SEATS;
        let is_at_maximum = shown_seats >= MAX_SEATS;
        let seats_label = seats_label_of(shown_seats);

        let remove_seat = move |_| {
            let fewer = fewer_seats_of(seats());
            seats.set(fewer);
        };

        let add_seat = move |_| {
            let more = more_seats_of(seats());
            seats.set(more);
        };

        div()
            .look(Look::new().flex().flex_col().items_center().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .disabled(is_at_minimum)
                            .on_click(remove_seat)
                            .aria_label("Remove a seat")
                            .child(MinusIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .flex()
                                    .using(|look, vars| look.min_w(vars.em(1.8)))
                                    .justify_center()
                                    .text_size(rems(2.25))
                                    .line_height(rems(2.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .role(Role::Status)
                            .child(MotionNumber::new().value(value)),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .disabled(is_at_maximum)
                            .on_click(add_seat)
                            .aria_label("Add a seat")
                            .child(PlusIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(seats_label),
            )
    }
}
