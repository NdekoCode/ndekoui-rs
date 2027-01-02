use ndekoui_gpui::html;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::number_field::{NumberField, NumberFieldChangeReason, NumberFieldInput};
use ndekoui_gpui::number_format::{NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::control_recipe;
use crate::components::ui::slider::{Slider, SliderThumbValue};

use super::data::Range;
use super::pricing_model::{Tick, format_count};

const MIN_NAME_GAP: f64 = 0.16;

const MIN_FACING_GAP: f64 = 0.34;

const NAME_ON_LEFT_FROM: f64 = 0.78;

const WHOLE_NUMBERS: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

fn input_look() -> Look {
    Look::new().h_8().w_16().px_2p5().text_right().tabular()
}

fn anchor_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .w_0()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn name_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_2()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
}

#[derive(Clone, Debug, PartialEq)]
struct TickMark {
    key: String,
    name: &'static str,
    share: f64,
    shows_name: bool,
}

fn amount_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn share_of(value: f64, range: Range) -> f64 {
    let span = range.max - range.min;
    let offset = value - range.min;
    offset / span
}

fn anchor_style_of(share: f64) -> Look {
    let percent = share * 100.0;
    Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent as f32)))
}

fn is_name_on_left(share: f64) -> bool {
    share >= NAME_ON_LEFT_FROM
}

fn name_side_of(share: f64) -> Look {
    if is_name_on_left(share) {
        return Look::new().right_1p5();
    }
    Look::new().left_1p5()
}

fn is_clear_between(first: Option<&Tick>, second: Option<&Tick>, range: Range) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return true;
    };
    let first_share = share_of(first.value, range);
    let second_share = share_of(second.value, range);
    let gap = second_share - first_share;
    let is_first_on_right = !is_name_on_left(first_share);
    let is_second_on_left = is_name_on_left(second_share);
    let is_facing = is_first_on_right && is_second_on_left;
    if is_facing {
        return gap >= MIN_FACING_GAP;
    }
    gap >= MIN_NAME_GAP
}

fn tick_before(ticks: &[Tick], index: usize) -> Option<&Tick> {
    let previous = index.checked_sub(1)?;
    ticks.get(previous)
}

fn has_room_for_name(ticks: &[Tick], index: usize, range: Range) -> bool {
    let tick = ticks.get(index);
    let before = tick_before(ticks, index);
    let after = ticks.get(index + 1);
    let is_clear_before = is_clear_between(before, tick, range);
    let is_clear_after = is_clear_between(tick, after, range);
    is_clear_before && is_clear_after
}

fn marks_of(ticks: &[Tick], range: Range) -> Vec<TickMark> {
    let mut marks = Vec::new();
    for (index, tick) in ticks.iter().enumerate() {
        let share = share_of(tick.value, range);
        let shows_name = has_room_for_name(ticks, index, range);
        let mark = TickMark {
            key: tick.key.clone(),
            name: tick.plan.name,
            share,
            shows_name,
        };
        marks.push(mark);
    }
    marks
}

struct TickAnchor {
    key: Key,
    mark: TickMark,
    presence: PresenceRow,
}

component!(TickAnchor);

impl TickAnchor {
    #[track_caller]
    pub fn new(mark: TickMark, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            mark,
            presence,
        }
    }
}

impl RenderOnce for TickAnchor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { mark, presence, .. } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let anchor_style = anchor_style_of(mark.share);
        let side = name_side_of(mark.share);
        let name_looks = cn([name_look(), side]);
        div().look(cn([anchor_style, anchor_look()])).child(
            div()
                .look(cn([
                    Look::new().absolute().top_0().left_0(),
                    presence.look(),
                ]))
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.3))
                            .absolute()
                            .top_0()
                            .left_0()
                            .h_2()
                            .w_px()
                            .translate_x(relative(-0.5)),
                    ),
                )
                .when(mark.shows_name, |parent| {
                    parent.child(div().look(name_looks).child(mark.name))
                })
                .carried(presence),
        )
    }
}

struct TickRow {
    key: Key,
    ticks: Vec<Tick>,
    range: Range,
}

component!(TickRow);

impl TickRow {
    #[track_caller]
    pub fn new(ticks: Vec<Tick>, range: Range) -> Self {
        Self {
            key: Key::here(),
            ticks,
            range,
        }
    }
}

impl RenderOnce for TickRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { ticks, range, .. } = self;

        let marks = marks_of(&ticks, range);
        let list = use_presence_list(
            window,
            cx,
            &marks,
            |mark: &TickMark| mark.key.clone(),
            PresenceMode::Sync,
        );
        div()
            .look(Look::new().container().relative().mt_neg_1().h_6())
            .data("aria-hidden", true)
            .children(
                list.rows()
                    .into_iter()
                    .map(|row| TickAnchor::new(row.item, row.presence).key(row.key.clone())),
            )
    }
}

pub struct MeterSlider {
    key: Key,
    id: String,
    label: &'static str,
    unit: &'static str,
    range: Range,
    value: f64,
    ticks: Vec<Tick>,
    value_text_of: Callback<f64, String>,
    on_value_change: EventHandler<f64>,
}

component!(MeterSlider);

#[allow(dead_code)]
impl MeterSlider {
    #[track_caller]
    pub fn new(
        range: Range,
        ticks: Vec<Tick>,
        value_text_of: impl Fn(f64) -> String + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            label: "",
            unit: "",
            range,
            value: 0.0,
            ticks,
            value_text_of: Callback::new(value_text_of),
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn unit(mut self, unit: &'static str) -> Self {
        self.unit = unit;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(f64) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for MeterSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            unit,
            range,
            value,
            ticks,
            value_text_of,
            on_value_change,
            ..
        } = self;

        let label_for = id.clone();
        let slider_value = vec![value];
        let thumb_labels = vec![label.to_string()];
        let own_input_look = cn([control_recipe(), input_look()]);
        let bubble = format_count(value);
        let change_from_slider = {
            let on_value_change = on_value_change.clone();
            move |next: Vec<f64>| {
                let amount = amount_of(&next);
                on_value_change.call(amount);
            }
        };
        let change_from_field = move |(next, _reason): (Option<f64>, NumberFieldChangeReason)| {
            let Some(next) = next else {
                return;
            };
            on_value_change.call(next);
        };
        let spoken_value_of = use_callback(
            window,
            cx,
            move |(_formatted, next, _index): (String, f64, usize)| value_text_of.call(next),
        );
        let draw_bubble = move |_index: usize| {
            SliderThumbValue::new()
                .child(bubble.clone())
                .into_any_element()
        };
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .r#for(label_for)
                            .child(label),
                    )
                    .child(
                        NumberField::new()
                            .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                            .id(id)
                            .value(value)
                            .min(range.min)
                            .max(range.max)
                            .step(range.step)
                            .locale(NumberLocale::EnUs)
                            .format(WHOLE_NUMBERS)
                            .on_value_change(change_from_field)
                            .child(NumberFieldInput::new().look(own_input_look))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_10()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(unit),
                            ),
                    ),
            )
            .child(
                Slider::new()
                    .value(slider_value)
                    .min(range.min)
                    .max(range.max)
                    .step(range.step)
                    .thumb_labels(thumb_labels)
                    .get_aria_value_text(Callback::new(move |event| spoken_value_of.call(event)))
                    .thumb_content(Callback::new(draw_bubble))
                    .on_value_change(change_from_slider),
            )
            .child(TickRow::new(ticks, range))
    }
}
