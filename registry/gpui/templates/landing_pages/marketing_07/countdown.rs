use gpui::Role;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::settle::SettleItem;

use super::data::{LAUNCH, LAUNCH_ANCHOR};
use super::flap_digit::FlapDigit;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const SECOND_MS: f64 = 1000.0;

const MINUTE_MS: f64 = 60.0 * SECOND_MS;

const HOUR_MS: f64 = 60.0 * MINUTE_MS;

const DAY_MS: f64 = 24.0 * HOUR_MS;

const MAX_DAYS: f64 = 99.0;

const TICK_MS: u64 = 1000;

type Parts = [u32; 4];

fn parts_of(now: f64) -> Parts {
    if now == 0.0 {
        return [0; 4];
    }
    let remaining = (LAUNCH.at - now).max(0.0);
    let days = (remaining / DAY_MS).floor().min(MAX_DAYS);
    let since_day = remaining % DAY_MS;
    let hours = (since_day / HOUR_MS).floor();
    let since_hour = remaining % HOUR_MS;
    let minutes = (since_hour / MINUTE_MS).floor();
    let since_minute = remaining % MINUTE_MS;
    let seconds = (since_minute / SECOND_MS).floor();
    let days = days as u32;
    let hours = hours as u32;
    let minutes = minutes as u32;
    let seconds = seconds as u32;
    [days, hours, minutes, seconds]
}

fn spoken_of(parts: &Parts) -> String {
    let [days, hours, minutes, _] = *parts;
    format!("{days} days, {hours} hours and {minutes} minutes to the launch")
}

struct FlapUnit {
    key: Key,
    value: u32,
    label: &'static str,
}

component!(FlapUnit);

impl FlapUnit {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
            label: "",
        }
    }

    pub fn value(mut self, value: u32) -> Self {
        self.value = value;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for FlapUnit {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { value, label, .. } = self;

        let tens = value / 10;
        let units = value % 10;
        div()
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().flex().gap_1())
                    .child(FlapDigit::new().value(tens))
                    .child(FlapDigit::new().value(units)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
    }
}

struct Flaps {
    key: Key,
}

component!(Flaps);

impl Flaps {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Flaps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_in_view_within(window, cx, InViewOptions::default());
        let now = use_now(window, cx, TICK_MS, view.is_in_view());
        let current = now();
        let parts = parts_of(current);
        let spoken = spoken_of(&parts);
        let is_over = current >= LAUNCH.at;
        div()
            .look(Look::new().flex().flex_col().items_center().gap_4())
            .child(view.probe())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .justify_center()
                            .gap_3()
                            .at_container(px(384.0), |look| look.gap_5()),
                    )
                    .role(Role::Timer)
                    .aria_label(spoken)
                    .children(LAUNCH.units.into_iter().enumerate().map(|(index, label)| {
                        FlapUnit::new().key(label).value(parts[index]).label(label)
                    })),
            )
            .when(is_over, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_sm()
                                .line_height(rems(1.25)),
                        )
                        .child(LAUNCH.launched),
                )
            })
    }
}

pub struct Countdown {
    key: Key,
}

component!(Countdown);
ndekoui_gpui::default_new!(Countdown);

#[allow(dead_code)]
impl Countdown {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Countdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .overflow_x_clip()
                    .px_4()
                    .py_16()
                    .at_container(px(384.0), |look| look.px_6().py_24())
                    .at_container(px(1024.0), |look| look.px_8()),
            )
            .child(page::name_place(LAUNCH_ANCHOR))
            .child(
                PopShape::new(ShapeKind::Circle, SeriesSlot::Three).look(
                    Look::new()
                        .top_10()
                        .right_6()
                        .size_12()
                        .at_container(px(768.0), |look| look.top_20().right(rems(7.0)).size_16()),
                ),
            )
            .child(
                PopShape::new(ShapeKind::Pill, SeriesSlot::Two)
                    .look(
                        Look::new()
                            .bottom_12()
                            .left_6()
                            .h_6()
                            .w(rems(3.5))
                            .rotate(6.0)
                            .at_container(px(768.0), |look| {
                                look.bottom_24().left(rems(7.0)).h_8().w_24()
                            }),
                    )
                    .delay(0.1),
            )
            .child(
                Reveal::new()
                    .look(Look::new().mx_auto().max_w(rems(48.0)))
                    .group_look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_8()
                            .text_center(),
                    )
                    .child(
                        SettleItem::new()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(LAUNCH.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mx_auto()
                                            .max_w(rems(36.0))
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(LAUNCH.description),
                            ),
                    )
                    .child(SettleItem::new().child(Flaps::new()))
                    .child(
                        SettleItem::new().child(
                            Button::new()
                                .size(ButtonSize::Lg)
                                .href("#")
                                .child(LAUNCH.action)
                                .child(ArrowRightIcon::new()),
                        ),
                    ),
            )
    }
}
