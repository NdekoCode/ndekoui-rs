use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use super::data::{PLAN, PRICING, PRICING_ANCHOR};
use super::feature_table::FeatureTable;

const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn format_price(amount: i32) -> String {
    let value = f64::from(amount);
    let options = PRICE_FORMAT;
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn seats_label_of(seats: i32) -> String {
    if seats == 1 {
        return "for 1 seat".to_string();
    }
    format!("for {seats} seats")
}

fn more_seats_of(seats: i32) -> i32 {
    let next = seats + 1;
    next.min(PLAN.max_seats)
}

fn fewer_seats_of(seats: i32) -> i32 {
    let next = seats - 1;
    next.max(PLAN.min_seats)
}

pub struct Pricing {
    key: Key,
}

component!(Pricing);
ndekoui_gpui::default_new!(Pricing);

#[allow(dead_code)]
impl Pricing {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seats = use_signal(window, cx, || PLAN.default_seats);
        let current_seats = seats();
        let can_remove_seat = current_seats > PLAN.min_seats;
        let can_add_seat = current_seats < PLAN.max_seats;
        let total = current_seats * PLAN.price_per_seat;
        let seat_price = format_price(PLAN.price_per_seat);
        let seats_label = seats_label_of(current_seats);
        let seats_value = f64::from(current_seats);
        let total_value = f64::from(total);
        let add_seat = {
            let seats = seats.clone();
            move |_| seats.with_mut(|value| *value = more_seats_of(*value))
        };
        let remove_seat = move |_| seats.with_mut(|value| *value = fewer_seats_of(*value));
        div()
            .look(
                Look::new()
                    .relative()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(page::name_place(PRICING_ANCHOR))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .sm(|look| look.gap(rems(3.5))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(PRICING.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(PRICING.description),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().items_start().gap_10().lg(|look| {
                                look.grid_columns(&[Track::Rem(22.0), Track::Fr(1.0)])
                                    .gap_16()
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .surface_brand()
                                            .relative()
                                            .flex()
                                            .flex_col()
                                            .gap_6()
                                            .rounded(theme().radius_xl)
                                            .p_6()
                                            .sm(|look| look.p_7())
                                            .lg(|look| look.sticky().top_8()),
                                    )
                                    .child(Wash::new())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(PLAN.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child(PLAN.description),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_baseline().gap_1p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(rems(2.25))
                                                            .line_height(rems(2.5))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .tabular(),
                                                    )
                                                    .child(seat_price),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child("per seat, per month"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_4(),
                                            )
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
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().card)
                                                            .ring(
                                                                theme().hairline,
                                                                theme().foreground.opacity(0.12),
                                                            )
                                                            .flex()
                                                            .items_center()
                                                            .gap_1()
                                                            .rounded_full()
                                                            .p_0p5()
                                                            .shadow_css(&[BoxShadow::new(
                                                                px(0.0),
                                                                px(1.0),
                                                                black().opacity(0.05),
                                                            )
                                                            .blur_radius(px(2.0))])
                                                            .dark(|look| {
                                                                look.bg(theme()
                                                                    .foreground
                                                                    .opacity(0.04))
                                                                    .ring_color(
                                                                        theme()
                                                                            .foreground
                                                                            .opacity(0.15),
                                                                    )
                                                            }),
                                                    )
                                                    .role(Role::Group)
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().rounded_full())
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label("Remove a seat")
                                                            .disabled(!can_remove_seat)
                                                            .focusable_when_disabled(true)
                                                            .on_click(remove_seat)
                                                            .child(MinusIcon::new()),
                                                    )
                                                    .child(
                                                        MotionNumber::new()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_6()
                                                                    .justify_center()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .value(seats_value),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().rounded_full())
                                                            .variant(ButtonVariant::Ghost)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label("Add a seat")
                                                            .disabled(!can_add_seat)
                                                            .focusable_when_disabled(true)
                                                            .on_click(add_seat)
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
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_size(px(13.0)),
                                                    )
                                                    .child("Total per month"),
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
                                                            .look(
                                                                Look::new().font_weight(
                                                                    FontWeight::SEMIBOLD,
                                                                ),
                                                            )
                                                            .value(total_value)
                                                            .format(PRICE_FORMAT),
                                                    )
                                                    .child(
                                                        WordRoll::new()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .text(seats_label)
                                                            .value(seats_value),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .href("#")
                                            .child(PLAN.action),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(PLAN.footnote),
                                    ),
                            )
                            .child(FeatureTable::new()),
                    ),
            )
    }
}
