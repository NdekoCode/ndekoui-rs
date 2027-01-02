use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

const NICE_FACTORS: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

fn bubble_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_fit()
        .translate_y(relative(-1.0))
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
}

fn bubble_motion_look() -> Look {
    Look::new()
        .origin(0.5, 1.0)
        .transition(Moves::OPACITY | Moves::MOVE, 125, Curve::OutStrong)
}

fn bubble_hidden_look() -> Look {
    Look::new().scale(0.97).opacity(0.0)
}

const START_SHARE: f64 = 1.0 / 3.0;

const END_SHARE: f64 = 2.0 / 3.0;

#[derive(Clone, Debug, PartialEq)]
pub struct NiceScale {
    pub top: f64,
    pub ticks: Vec<f64>,
}

pub fn nice_scale(max_value: f64, max_lines: f64) -> NiceScale {
    let safe_max = max_value.max(1.0);
    let rough_step = safe_max / max_lines;
    let logarithm = rough_step.log10();
    let exponent = logarithm.floor();
    let magnitude = 10f64.powf(exponent);
    let factor = NICE_FACTORS.iter().find(|candidate| {
        let candidate_step = *candidate * magnitude;
        candidate_step >= rough_step
    });
    let safe_factor = factor.copied().unwrap_or(10.0);
    let step = safe_factor * magnitude;
    let lines = safe_max / step;
    let line_count = lines.ceil();
    let top = line_count * step;
    let line_total = line_count as usize;
    let tick_count = line_total + 1;
    let mut ticks = Vec::new();
    for index in 0..tick_count {
        let position = index as f64;
        ticks.push(position * step);
    }
    NiceScale { top, ticks }
}

pub fn column_center_of(index: usize, count: usize) -> f64 {
    let position = index as f64;
    let center = position + 0.5;
    let columns = count as f64;
    center / columns
}

pub fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent}%")
}

pub fn px_of(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    format!("{value}px")
}

fn column_index_at(share: f64, count: usize) -> usize {
    let columns = count as f64;
    let scaled = share * columns;
    let raw_index = scaled.floor();
    let last_column = count.saturating_sub(1);
    let last_index = last_column as f64;
    let clamped_high = raw_index.min(last_index);
    let clamped = clamped_high.max(0.0);
    clamped as usize
}

async fn column_index_from(
    plot: Option<FocusHandle>,
    client_x: f64,
    count: usize,
) -> Option<usize> {
    let plot = plot?;
    let rect = page::rect_of(&plot).ok()?;
    let offset = client_x - rect.origin.x;
    let share = offset / rect.size.width;
    let index = column_index_at(share, count);
    Some(index)
}

async fn is_keyboard_focus() -> bool {
    page::is_focus_visible()
}

fn stepped_index_of(key: &str, current: usize, count: usize) -> Option<usize> {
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

#[derive(Clone, Copy, PartialEq)]
pub struct ActiveIndex {
    count: usize,
    shown: usize,
    is_active: bool,
    is_reading_by_keys: bool,
    plot: Signal<Option<FocusHandle>>,
    pointer_index: Signal<Option<usize>>,
    key_index: Signal<Option<usize>>,
    last_index: Signal<usize>,
}

impl ActiveIndex {
    pub fn shown_index(&self) -> usize {
        self.shown
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn is_reading_by_keys(&self) -> bool {
        self.is_reading_by_keys
    }

    pub fn mount(&self, event: FocusHandle) {
        let plot = self.plot;
        plot.set(Some(event));
    }

    pub fn point_at(&self, event: PointerEvent) {
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        let count = self.count;
        let pointer_index = self.pointer_index;
        let last_index = self.last_index;
        spawn(async move {
            let index = column_index_from(plot, client_x, count).await;
            let Some(index) = index else {
                return;
            };
            pointer_index.set(Some(index));
            last_index.set(index);
        });
    }

    pub fn leave(&self, event: PointerEvent) {
        let is_mouse = event.pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        let pointer_index = self.pointer_index;
        pointer_index.set(None);
    }

    pub fn focus(&self) {
        let key_index = self.key_index;
        let last_index = self.last_index;
        spawn(async move {
            let is_keyboard = is_keyboard_focus().await;
            if !is_keyboard {
                return;
            }
            let last = *last_index.peek();
            key_index.set(Some(last));
        });
    }

    pub fn blur(&self) {
        let key_index = self.key_index;
        let pointer_index = self.pointer_index;
        key_index.set(None);
        pointer_index.set(None);
    }

    pub fn step(&self, event: KeyDownEvent) {
        let key = html::key_of(&event).to_string();
        let key_index = self.key_index;
        if key == "Escape" {
            key_index.set(None);
            return;
        }
        let held = *self.key_index.peek();
        let last = *self.last_index.peek();
        let current = held.unwrap_or(last);
        let next = stepped_index_of(&key, current, self.count);
        let Some(next) = next else {
            return;
        };
        prevent_default();
        let pointer_index = self.pointer_index;
        let last_index = self.last_index;
        pointer_index.set(None);
        key_index.set(Some(next));
        last_index.set(next);
    }
}

#[track_caller]
pub fn use_active_index(
    window: &mut Window,
    cx: &mut App,
    count: usize,
    default_index: usize,
) -> ActiveIndex {
    let plot = use_signal(window, cx, || None);
    let pointer_index = use_signal(window, cx, || None::<usize>);
    let key_index = use_signal(window, cx, || None::<usize>);
    let last_index = use_signal(window, cx, || default_index);
    let pointer = pointer_index();
    let key = key_index();
    let active = pointer.or(key);
    let last = last_index();
    let wanted = active.unwrap_or(last);
    let highest_index = count.saturating_sub(1);
    let shown = wanted.min(highest_index);
    ActiveIndex {
        count,
        shown,
        is_active: active.is_some(),
        is_reading_by_keys: key.is_some(),
        plot,
        pointer_index,
        key_index,
        last_index,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleAlign {
    Start,
    Center,
    End,
}

impl BubbleAlign {
    fn look(self) -> Look {
        match self {
            Self::Start => Look::new().translate_x(rems(-0.75)),
            Self::Center => Look::new().translate_x(relative(-0.5)),
            Self::End => Look::new().translate_x_calc(-1.0, px(12.0)),
        }
    }
}

pub fn bubble_align_of(index: usize, count: usize) -> BubbleAlign {
    let last_column = count.saturating_sub(1);
    let last_index = last_column.max(1);
    let position = index as f64;
    let span = last_index as f64;
    let share = position / span;
    if share < START_SHARE {
        return BubbleAlign::Start;
    }
    if share > END_SHARE {
        return BubbleAlign::End;
    }
    BubbleAlign::Center
}

fn hidden_look_of(is_visible: bool) -> Look {
    if is_visible {
        return Look::new();
    }
    bubble_hidden_look()
}

pub struct ChartBubble {
    key: Key,
    left: String,
    top: f64,
    align: BubbleAlign,
    is_visible: bool,
    children: Vec<AnyElement>,
}

component!(ChartBubble);

#[allow(dead_code)]
impl ChartBubble {
    #[track_caller]
    pub fn new(align: BubbleAlign) -> Self {
        Self {
            key: Key::here(),
            left: String::new(),
            top: 0.0,
            align,
            is_visible: false,
            children: Vec::new(),
        }
    }

    pub fn left(mut self, left: impl Into<String>) -> Self {
        self.left = left.into();
        self
    }

    pub fn top(mut self, top: f64) -> Self {
        self.top = top;
        self
    }

    pub fn is_visible(mut self, is_visible: bool) -> Self {
        self.is_visible = is_visible;
        self
    }
}

impl ParentElement for ChartBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChartBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            left,
            top,
            align,
            is_visible,
            children,
            ..
        } = self;

        let top_px = px_of(top);
        let hidden = hidden_look_of(is_visible);
        let look = cn([bubble_look(), bubble_motion_look(), align.look(), hidden]);
        div()
            .look(cn([
                Look::new().pointer_events_none().absolute().z(10).w_0(),
                Look::new().left(css_length(&left)).top(css_length(&top_px)),
            ]))
            .data("aria-hidden", true)
            .child(div().look(look).children(children))
    }
}
