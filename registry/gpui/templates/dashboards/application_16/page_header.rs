use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{PERIODS, PeriodId, period_from_value};
use super::period_data::data_of;

fn range_labels() -> Vec<String> {
    let mut labels = Vec::new();
    for period in &PERIODS {
        let data = data_of(period.value);
        labels.push(data.range_label.clone());
    }
    labels
}

fn period_segments() -> Vec<Segment> {
    let mut segments = Vec::new();
    for period in &PERIODS {
        let value = period.value.value();
        segments.push(Segment::new(value, period.label));
    }
    segments
}

pub struct PageHeader {
    key: Key,
    period: PeriodId,
    can_replay: bool,
    on_period_change: EventHandler<PeriodId>,
    on_replay: EventHandler<()>,
    on_open_menu: EventHandler<()>,
}

component!(PageHeader);

#[allow(dead_code)]
impl PageHeader {
    #[track_caller]
    pub fn new(period: PeriodId) -> Self {
        Self {
            key: Key::here(),
            period,
            can_replay: false,
            on_period_change: Callback::new(|_| {}),
            on_replay: Callback::new(|_| {}),
            on_open_menu: Callback::new(|_| {}),
        }
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_period_change(mut self, on_period_change: impl Fn(PeriodId) + 'static) -> Self {
        self.on_period_change = Callback::new(on_period_change);
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_open_menu(mut self, on_open_menu: impl Fn(()) + 'static) -> Self {
        self.on_open_menu = Callback::new(on_open_menu);
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            period,
            can_replay,
            on_period_change,
            on_replay,
            on_open_menu,
            ..
        } = self;

        let range_label = data_of(period).range_label.clone();
        let change_period = move |value: String| {
            let picked = period_from_value(&value);
            on_period_change.call(picked);
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_3()
                    .py_2(),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .at_container(px(768.0), |look| look.hidden()),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .data("menu-open", true)
                            .aria_label("Open the sections")
                            .aria_haspopup("dialog")
                            .on_click(move |_| on_open_menu.call(()))
                            .child(MenuIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .pl_1()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .whitespace_nowrap(),
                                    )
                                    .child("Marketing"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        WordRoll::new().text(range_label).labels(range_labels()),
                                    ),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative data"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |_| on_replay.call(()))
                            .label("Replay"),
                    )
                    .child(
                        Segments::new()
                            .value(period.value())
                            .segments(period_segments())
                            .on_value_change(change_period)
                            .label("Period"),
                    ),
            )
    }
}
