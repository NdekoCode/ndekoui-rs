use ndekoui_gpui::prelude::*;

use super::path::y_of;
use super::scale::{Domain, Scale, column_center_of};

pub const LABEL_ROOM_PX: f64 = 56.0;

fn tick_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_0()
        .translate_y(relative(-0.5))
        .text_size(px(11.0))
        .tabular()
}

fn gridline_look() -> Look {
    Look::new().hairline_t().absolute().left_0().right_0()
}

fn label_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .text_size(px(11.0))
        .whitespace_nowrap()
        .tabular()
}

fn top_style_of(tick: f64, domain: Domain, height: f64) -> Look {
    let y = y_of(tick, domain, height);
    let top = px(y as f32);
    Look::new().top(top)
}

pub struct ValueAxis {
    key: Key,
    scale: Scale,
    height: f64,
    format: Callback<f64, String>,
    look: Option<Look>,
}

component!(ValueAxis);

#[allow(dead_code)]
impl ValueAxis {
    #[track_caller]
    pub fn new(scale: Scale, format: impl Fn(f64) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            scale,
            height: 0.0,
            format: Callback::new(format),
            look: None,
        }
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ValueAxis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            scale,
            height,
            format,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().w_9().flex_shrink_0(), caller_looks]);
        let size = px(height as f32);
        let domain = scale.domain();
        div()
            .look(cn([looks, Look::new().h(size)]))
            .data("aria-hidden", true)
            .children(scale.ticks.iter().copied().map(|tick| {
                div()
                    .id(tick.to_string())
                    .look(cn([tick_look(), top_style_of(tick, domain, height)]))
                    .child(format.call(tick))
            }))
    }
}

pub fn grid_tone_of(tick: f64, scale: &Scale) -> Look {
    let is_zero = tick == 0.0;
    let crosses_zero = scale.min < 0.0;
    let is_strong = is_zero && crosses_zero;
    if is_strong {
        return Look::new().border_color(theme().foreground.opacity(0.25));
    }
    Look::new().border_color(theme().border)
}

pub struct GridLines {
    key: Key,
    scale: Scale,
    height: f64,
}

component!(GridLines);

#[allow(dead_code)]
impl GridLines {
    #[track_caller]
    pub fn new(scale: Scale) -> Self {
        Self {
            key: Key::here(),
            scale,
            height: 0.0,
        }
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for GridLines {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { scale, height, .. } = self;

        let domain = scale.domain();
        div()
            .look(Look::new().pointer_events_none().absolute().inset_0())
            .data("aria-hidden", true)
            .children(scale.ticks.iter().copied().map(|tick| {
                div().id(tick.to_string()).look(cn([
                    cn([gridline_look(), grid_tone_of(tick, &scale)]),
                    top_style_of(tick, domain, height),
                ]))
            }))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisLabel {
    pub id: String,
    pub text: String,
    pub ratio: f64,
    pub is_strong: bool,
}

pub fn label_step_of(count: usize, plot_width: f64) -> usize {
    let fitting = (plot_width / LABEL_ROOM_PX).floor();
    let label_count = fitting.max(1.0);
    let step = (count as f64 / label_count).ceil();
    let at_least_one = step.max(1.0);
    at_least_one as usize
}

pub fn spaced_labels_of(labels: Vec<AxisLabel>, step: usize) -> Vec<AxisLabel> {
    let last_index = labels.len().saturating_sub(1);
    labels
        .into_iter()
        .enumerate()
        .filter(|(index, _)| {
            let from_last = last_index - index;
            from_last.is_multiple_of(step)
        })
        .map(|(_, label)| label)
        .collect()
}

pub fn position_labels_of(
    labels: &[String],
    plot_width: f64,
    strong_index: Option<usize>,
) -> Vec<AxisLabel> {
    let count = labels.len();
    let all: Vec<AxisLabel> = labels
        .iter()
        .enumerate()
        .map(|(index, text)| AxisLabel {
            id: format!("{index}-{text}"),
            text: text.clone(),
            ratio: column_center_of(index, count),
            is_strong: strong_index == Some(index),
        })
        .collect();
    let step = label_step_of(count, plot_width);
    spaced_labels_of(all, step)
}

fn strong_of(is_strong: bool) -> Look {
    if is_strong {
        return Look::new()
            .text_color(theme().foreground)
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LabelAlign {
    #[default]
    Spread,
    Center,
}

fn label_style_of(label: &AxisLabel, align: LabelAlign) -> Look {
    let left = relative(label.ratio as f32);
    if align == LabelAlign::Center {
        return Look::new().left(left).translate_x(relative(-0.5));
    }
    let shift = -label.ratio as f32;
    Look::new().left(left).translate_x(relative(shift))
}

pub struct CategoryAxis {
    key: Key,
    labels: Vec<AxisLabel>,
    align: LabelAlign,
    look: Option<Look>,
}

component!(CategoryAxis);

#[allow(dead_code)]
impl CategoryAxis {
    #[track_caller]
    pub fn new(labels: Vec<AxisLabel>) -> Self {
        Self {
            key: Key::here(),
            labels,
            align: Default::default(),
            look: None,
        }
    }

    pub fn align(mut self, align: LabelAlign) -> Self {
        self.align = align;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CategoryAxis {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            labels,
            align,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().h_4(), caller_looks]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .children(labels.into_iter().map(|label| {
                div()
                    .id(label.id.clone())
                    .look(cn([
                        cn([label_look(), strong_of(label.is_strong)]),
                        label_style_of(&label, align),
                    ]))
                    .child(label.text.clone())
            }))
    }
}
