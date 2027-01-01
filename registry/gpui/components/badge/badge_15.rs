use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::use_hover::use_hover;

#[derive(Clone, Copy, PartialEq)]
enum Period {
    Monthly,
    Yearly,
}

fn amount_of(period: Period) -> f64 {
    match period {
        Period::Monthly => 24.0,
        Period::Yearly => 240.0,
    }
}

fn caption_of(period: Period) -> &'static str {
    match period {
        Period::Monthly => "Billed monthly",
        Period::Yearly => "Billed yearly",
    }
}

fn period_of(value: &str) -> Period {
    if value == "yearly" {
        return Period::Yearly;
    }
    Period::Monthly
}

fn value_of(period: Period) -> &'static str {
    match period {
        Period::Monthly => "monthly",
        Period::Yearly => "yearly",
    }
}

fn periods() -> Vec<Segment> {
    vec![
        Segment::new("monthly", "Monthly"),
        Segment::new("yearly", "Yearly"),
    ]
}

const WHOLE_DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const MONTHLY_HOLD_MS: f64 = 1800.0;

const YEARLY_HOLD_MS: f64 = 3000.0;

const RESTART_HOLD_MS: f64 = 1500.0;

fn pill_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .flex()
        .h_11()
        .items_center()
        .rounded_full()
        .px_5()
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
}

fn spoken_amount_of(amount: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &WHOLE_DOLLARS);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn announcement_of(period: Period) -> String {
    let amount = spoken_amount_of(amount_of(period));
    let caption = caption_of(period).to_lowercase();
    format!("{amount}, {caption}")
}

struct PricePill {
    key: Key,
    amount: f64,
    caption: String,
}

component!(PricePill);

impl PricePill {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            amount: 0.0,
            caption: String::new(),
        }
    }

    pub fn amount(mut self, amount: f64) -> Self {
        self.amount = amount;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }
}

impl RenderOnce for PricePill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            amount, caption, ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                div().look(pill_look()).child(
                    AnimatedSize::new()
                        .r#as(AnimatedSizeAs::Span)
                        .axis(SizeAxis::Width)
                        .content_look(Look::new().flex().items_baseline())
                        .child(
                            MotionNumber::new()
                                .look(Look::new().line_height(rems(2.0)))
                                .value(amount)
                                .format(WHOLE_DOLLARS),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(WordRoll::new().text(caption).value(amount)),
            )
    }
}

pub struct Badge15 {
    key: Key,
}

component!(Badge15);
ndekoui_gpui::default_new!(Badge15);

#[allow(dead_code)]
impl Badge15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period = use_signal(window, cx, || Period::Monthly);
        let announcement = use_signal(window, cx, String::new);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(MONTHLY_HOLD_MS, {
                    let period = period.clone();
                    move || period.set(Period::Yearly)
                }),
                AutoplayStep::new(YEARLY_HOLD_MS, {
                    let period = period.clone();
                    move || period.set(Period::Monthly)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(RESTART_HOLD_MS)
                .on_reset({
                    let period = period.clone();
                    move || period.set(Period::Monthly)
                })
                .enabled(!hover.is_hovered()),
        );
        let kept = use_kept_height(window, cx);
        let choose = {
            let announcement = announcement.clone();
            let period = period.clone();
            move |value: String| {
                let next = period_of(&value);
                period.set(next);
                announcement.set(announcement_of(next));
            }
        };
        let shown = period();
        html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_5(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                PricePill::new()
                    .amount(amount_of(shown))
                    .caption(caption_of(shown)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_2())
                    .child(
                        Segments::new()
                            .value(value_of(shown))
                            .segments(periods())
                            .on_value_change(choose)
                            .label("Billing period"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative prices"),
                    ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
