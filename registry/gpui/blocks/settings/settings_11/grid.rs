use gpui::Role;
use ndekoui_gpui::icons::{BellIcon, MailIcon, SmartphoneIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::model::{CHANNELS, Channel, EVENTS, GROUPS, Matrix, Reach, rows_in};

fn columns_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[
            Track::Fr(1.0),
            Track::Rem(3.0),
            Track::Rem(3.0),
            Track::Rem(3.0),
        ])
        .items_center()
        .gap_x_1()
        .at_container(px(576.0), |look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(6.0),
                Track::Rem(6.0),
                Track::Rem(6.0),
            ])
        })
}

fn channel_icon_of(channel: Channel) -> AnyElement {
    match channel {
        Channel::App => BellIcon.draw().into_any_element(),
        Channel::Email => MailIcon.draw().into_any_element(),
        Channel::Phone => SmartphoneIcon.draw().into_any_element(),
    }
}

struct ChannelHead {
    key: Key,
    channel: Channel,
    matrix: Signal<Matrix>,
}

component!(ChannelHead);

impl ChannelHead {
    #[track_caller]
    pub fn new(channel: Channel, matrix: Signal<Matrix>) -> Self {
        Self {
            key: Key::here(),
            channel,
            matrix,
        }
    }
}

impl RenderOnce for ChannelHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            channel, matrix, ..
        } = self;

        let matrix = matrix;
        let reach = matrix.read().column(channel);
        let is_paused = matrix.read().is_paused;
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1p5()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .svg_look(|look| look.size_4()),
                    )
                    .data("aria-hidden", true)
                    .child(channel_icon_of(channel)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .at_container(px(576.0), |look| look.hidden()),
                    )
                    .child(channel.short()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .at_container(px(576.0), |look| look.block()),
                    )
                    .child(channel.label()),
            )
            .child(
                Checkbox::new()
                    .checked(reach == Reach::All)
                    .indeterminate(reach == Reach::Some)
                    .disabled(is_paused)
                    .aria_label(format!("All events: {}", channel.label()))
                    .on_checked_change(move |_: bool| matrix.write().toggle_column(channel)),
            )
    }
}

struct EventRow {
    key: Key,
    row: usize,
    matrix: Signal<Matrix>,
}

component!(EventRow);

impl EventRow {
    #[track_caller]
    pub fn new(matrix: Signal<Matrix>) -> Self {
        Self {
            key: Key::here(),
            row: 0,
            matrix,
        }
    }

    pub fn row(mut self, row: usize) -> Self {
        self.row = row;
        self
    }
}

impl RenderOnce for EventRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, matrix, .. } = self;

        let matrix = matrix;
        let event = &EVENTS[row];
        div()
            .look(cn([
                columns_look(),
                Look::new()
                    .mx_neg_2()
                    .rounded(theme().radius_lg)
                    .px_2()
                    .py_2p5()
                    .transition(Moves::COLORS, 150, Curve::Default)
                    .hover(|look| look.bg(theme().foreground.opacity(0.02))),
            ]))
            .child(
                div()
                    .look(Look::new().min_w_0().pr_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(event.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(event.hint),
                    ),
            )
            .children(CHANNELS.into_iter().map(|channel| {
                div()
                    .id(channel.label())
                    .look(Look::new().flex().justify_center())
                    .child(
                        Checkbox::new()
                            .checked(matrix.read().is_on(row, channel))
                            .disabled(!matrix.read().can_change(row, channel))
                            .aria_label(format!("{}: {}", event.label, channel.label()))
                            .on_checked_change({
                                let matrix = matrix.clone();
                                let row = row.clone();
                                move |_: bool| matrix.write().toggle(row, channel)
                            }),
                    )
            }))
    }
}

pub struct MatrixGrid {
    key: Key,
    matrix: Signal<Matrix>,
}

component!(MatrixGrid);

#[allow(dead_code)]
impl MatrixGrid {
    #[track_caller]
    pub fn new(matrix: Signal<Matrix>) -> Self {
        Self {
            key: Key::here(),
            matrix,
        }
    }
}

impl RenderOnce for MatrixGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { matrix, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                div()
                    .look(columns_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .self_end()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Tell me when"),
                    )
                    .children(
                        CHANNELS
                            .into_iter()
                            .map(|channel| ChannelHead::new(channel, matrix).key(channel.label())),
                    ),
            )
            .children(GROUPS.into_iter().map(|group| {
                div()
                    .id(group)
                    .look(Look::new().flex().flex_col())
                    .role(Role::Region)
                    .aria_label(group)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(group),
                    )
                    .child(
                        div().look(Look::new()).role(Role::List).children(
                            rows_in(group)
                                .into_iter()
                                .map(|row| EventRow::new(matrix).key(row).row(row)),
                        ),
                    )
            }))
    }
}
