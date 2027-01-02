use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::data::PeriodId;

const GROW_MS: u64 = 600;

const STAGGER_MS: u64 = 20;

fn grows_of(has_changed: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    has_changed
}

fn tone_of(is_latest: bool) -> Look {
    if is_latest {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().primary.opacity(0.35))
}

fn height_share_of(value: u32, tallest: u32) -> f64 {
    if tallest == 0 {
        return 0.0;
    }
    f64::from(value) / f64::from(tallest)
}

fn tallest_of(values: &[u32]) -> u32 {
    let highest = values.iter().copied().max();
    let highest = highest.unwrap_or_default();
    highest.max(1)
}

fn row_label_of(index: usize) -> String {
    let number = index + 1;
    number.to_string()
}

/// The height comes from nothing when the period has just changed.
fn growing_of(bar: Look, grows: bool, delay_ms: u64) -> Look {
    if !grows {
        return bar;
    }
    bar.transition(Moves::SIZE, GROW_MS, Curve::OutStrong)
        .transition_delay(delay_ms)
        .starting(|look| look.h(relative(0.0)))
}

struct Bar {
    key: Key,
    share: f64,
    delay_ms: u64,
    is_latest: bool,
    grows: bool,
}

component!(Bar);

impl Bar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            delay_ms: 0,
            is_latest: false,
            grows: false,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn delay_ms(mut self, delay_ms: u64) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    pub fn is_latest(mut self, is_latest: bool) -> Self {
        self.is_latest = is_latest;
        self
    }

    pub fn grows(mut self, grows: bool) -> Self {
        self.grows = grows;
        self
    }
}

impl RenderOnce for Bar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            share,
            delay_ms,
            is_latest,
            grows,
            ..
        } = self;

        let bar = Look::new()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(relative(share as f32));
        let look = cn([growing_of(bar, grows, delay_ms), tone_of(is_latest)]);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .relative()
                    .flex_1()
                    .overflow_hidden()
                    .rounded(px(3.0)),
            )
            .child(div().look(look))
    }
}

pub struct DayChart {
    key: Key,
    period_id: PeriodId,
    values: &'static [u32],
    labels: [&'static str; 3],
    caption: String,
    has_changed: bool,
}

component!(DayChart);

#[allow(dead_code)]
impl DayChart {
    #[track_caller]
    pub fn new(period_id: PeriodId, values: &'static [u32], labels: [&'static str; 3]) -> Self {
        Self {
            key: Key::here(),
            period_id,
            values,
            labels,
            caption: String::new(),
            has_changed: false,
        }
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    pub fn has_changed(mut self, has_changed: bool) -> Self {
        self.has_changed = has_changed;
        self
    }
}

impl RenderOnce for DayChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            period_id,
            values,
            labels,
            caption,
            has_changed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let grows = grows_of(has_changed, should_reduce_motion());
        let period_key = period_id.key();
        let tallest = tallest_of(values);
        let last_index = values.len().saturating_sub(1);
        div()
            .look(Look::new().relative().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().h(rems(7.0)).items_stretch().gap_0p5())
                    .data("aria-hidden", true)
                    .children(values.iter().copied().enumerate().map(|(index, value)| {
                        Bar::new()
                            .key(format!("{period_key}-{index}"))
                            .share(height_share_of(value, tallest))
                            .delay_ms(index as u64 * STAGGER_MS)
                            .is_latest(index == last_index)
                            .grows(grows)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .children(labels.into_iter().map(|label| div().id(label).child(label))),
            )
            .child(div().look(Look::new().sr_only()).child(
                html::table().child(html::caption().child(caption)).child(
                    html::table_part().children(values.iter().copied().enumerate().map(
                        |(index, value)| {
                            html::table_row()
                                .key(index)
                                .child(html::table_cell().child(row_label_of(index)))
                                .child(html::table_cell().child(value.to_string()))
                        },
                    )),
                ),
            ))
    }
}
