#![allow(dead_code, reason = "a screen uses only some of the plot")]

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;

pub const PLOT_WIDTH: f64 = 1000.0;

fn plot_look() -> Look {
    Look::new()
        .relative()
        .w_full()
        .cursor_crosshair()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const FALLBACK_WIDTH: f64 = 480.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: f64,
    pub max: f64,
}

impl Bounds {
    pub fn of(series: &[&[f64]]) -> Self {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for values in series {
            for value in *values {
                min = min.min(*value);
                max = max.max(*value);
            }
        }
        if min > max {
            return Self { min: 0.0, max: 1.0 };
        }
        let span = (max - min).max(0.01);
        let padding = span * 0.08;
        Self {
            min: min - padding,
            max: max + padding,
        }
    }

    pub fn top_of(&self, value: f64, height: f64) -> f64 {
        let span = self.max - self.min;
        let share = (self.max - value) / span;
        share * height
    }
}

pub fn left_share_of(index: usize, count: usize) -> f64 {
    let last_index = count.saturating_sub(1).max(1);
    index as f64 / last_index as f64
}

pub fn line_of(values: &[f64], bounds: Bounds, height: f64) -> String {
    let count = values.len();
    let mut path = String::new();
    for (index, value) in values.iter().enumerate() {
        let x = left_share_of(index, count) * PLOT_WIDTH;
        let y = bounds.top_of(*value, height);
        let mut command = 'L';
        if index == 0 {
            command = 'M';
        }
        let point = format!("{command}{x:.1} {y:.1}");
        path.push_str(&point);
    }
    path
}

pub fn area_of(line: &str, height: f64) -> String {
    if line.is_empty() {
        return String::new();
    }
    format!("{line}V{height}H0Z")
}

fn index_at(x: f64, width: f64, count: usize) -> usize {
    let last_index = count.saturating_sub(1) as f64;
    let share = (x / width).clamp(0.0, 1.0);
    let place = (share * last_index).round();
    place as usize
}

fn stepped_of(key: &str, current: usize, count: usize) -> Option<usize> {
    let last_index = count.saturating_sub(1);
    match key {
        "ArrowRight" => {
            let next = current + 1;
            Some(next.min(last_index))
        }
        "ArrowLeft" => Some(current.saturating_sub(1)),
        "Home" => Some(0),
        "End" => Some(last_index),
        _ => None,
    }
}

pub struct ReadPlot {
    key: Key,
    label: String,
    count: usize,
    height: f64,
    active: Option<usize>,
    on_active: EventHandler<Option<usize>>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ReadPlot);
ndekoui_gpui::default_new!(ReadPlot);

#[allow(dead_code)]
impl ReadPlot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            count: 0,
            height: 0.0,
            active: None,
            on_active: Callback::new(|_| {}),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    pub fn active(mut self, active: usize) -> Self {
        self.active = Some(active);
        self
    }

    pub fn on_active(mut self, on_active: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_active = Callback::new(on_active);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ReadPlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ReadPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            count,
            height,
            active,
            on_active,
            look,
            children,
            ..
        } = self;

        let measured = use_measured_size(window, cx);
        let size = measured.size();
        let width = size.map_or(FALLBACK_WIDTH, |size| size.width).max(1.0);
        let caller_looks = look.unwrap_or_default();
        let point = {
            let count = count.clone();
            let on_active = on_active.clone();
            let width = width.clone();
            move |event: PointerEvent| {
                let x = event.element_coordinates().x;
                on_active.call(Some(index_at(x, width, count)));
            }
        };
        let leave = {
            let on_active = on_active.clone();
            move |event: PointerEvent| {
                if event.pointer_type() == "mouse" {
                    on_active.call(None);
                }
            }
        };
        let press_key = {
            let active = active.clone();
            let count = count.clone();
            let on_active = on_active.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key == "Escape" {
                    on_active.call(None);
                    return;
                }
                let current = active.unwrap_or(count.saturating_sub(1));
                let Some(next) = stepped_of(&key, current, count) else {
                    return;
                };
                prevent_default();
                on_active.call(Some(next));
            }
        };
        let left = active.map(|index| left_share_of(index, count) * width);
        html::tag()
            .look(cn([
                cn([plot_look(), caller_looks]),
                Look::new().h(px(height as f32)),
            ]))
            .role(Role::Group)
            .tabindex(0)
            .aria_label(label)
            .on_pointer_move(point.clone())
            .on_pointer_down(point)
            .on_pointer_leave(leave)
            .on_key_down(press_key)
            .on_blur(move |_| on_active.call(None))
            .child(
                div()
                    .look(Look::new().pointer_events_none().absolute().inset_0())
                    .children(children),
            )
            .when_some(left, |parent, left| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .border_color(theme().foreground.opacity(0.3))
                                .pointer_events_none()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .border_l_1()
                                .border_dashed(),
                            Look::new().translate_x(px(left as f32)),
                        ]))
                        .data("aria-hidden", true),
                )
            })
            .child(measured.probe())
    }
}

pub struct PlotDot {
    key: Key,
    left_share: f64,
    top: f64,
    color: &'static str,
}

component!(PlotDot);
ndekoui_gpui::default_new!(PlotDot);

#[allow(dead_code)]
impl PlotDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            left_share: 0.0,
            top: 0.0,
            color: "",
        }
    }

    pub fn left_share(mut self, left_share: f64) -> Self {
        self.left_share = left_share;
        self
    }

    pub fn top(mut self, top: f64) -> Self {
        self.top = top;
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for PlotDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            left_share,
            top,
            color,
            ..
        } = self;

        let left = left_share * 100.0;
        div()
            .look(cn([
                Look::new()
                    .ring(px(2.0), theme().card)
                    .absolute()
                    .size_2p5()
                    .translate(relative(-0.5), relative(-0.5))
                    .rounded_full(),
                Look::new()
                    .left(relative(left as f32 / 100.0))
                    .top(px(top as f32))
                    .bg(css_color(color)),
            ]))
            .data("aria-hidden", true)
    }
}
