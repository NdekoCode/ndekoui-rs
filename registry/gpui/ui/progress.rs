#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::Role;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::{ProgressState, ProgressStatus};

const DEFAULT_MIN: f64 = 0.0;
const DEFAULT_MAX: f64 = 100.0;
const PERCENT: f64 = 100.0;

fn root() -> Look {
    Look::new().flex().w_full().flex_col().gap_2()
}

fn track() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .h_1p5()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn fill(share: Option<f64>) -> Look {
    let fill = Look::new().bg(theme().primary).h_full().rounded_full();
    let Some(share) = share else {
        return fill.w(relative(1.0 / 3.0)).animate(Animation::Pulse);
    };
    fill.w(relative(share as f32))
        .transition(Moves::SIZE, 500, Curve::OutStrong)
}

fn label() -> Look {
    Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn value() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .tabular()
}

fn share_of(state: &ProgressState, min: f64, max: f64) -> Option<f64> {
    let percentage = state.percentage?;
    let has_range = max > min;
    if !has_range {
        return Some(1.0);
    }
    Some(percentage / PERCENT)
}

/// The words a look can wait for: `progressing`, `complete`, `indeterminate`.
fn told(part: Boxed, status: ProgressStatus) -> Boxed {
    part.data("progressing", status == ProgressStatus::Progressing)
        .data("complete", status == ProgressStatus::Complete)
        .data("indeterminate", status == ProgressStatus::Indeterminate)
}

pub struct Progress {
    key: Key,
    value: Option<f64>,
    min: f64,
    max: f64,
    label: Option<SharedString>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Progress);
ndekoui_gpui::default_new!(Progress);

impl Progress {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: None,
            min: DEFAULT_MIN,
            max: DEFAULT_MAX,
            label: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Progress {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let state = ProgressState::new(self.value, self.min, self.max, None);
        let status = state.status;
        let share = share_of(&state, self.min, self.max);
        let filled = div().id("indicator").look(fill(share));
        let bar = div().id("track").look(track()).child(told(filled, status));
        let root = div()
            .id("progress")
            .look(cn([root(), self.look]))
            .role(Role::ProgressIndicator)
            .aria_min_numeric_value(self.min)
            .aria_max_numeric_value(self.max)
            .aria_value(state.default_value_text())
            .when_some(state.value, |root, value| root.aria_numeric_value(value))
            .when_some(self.label, |root, label| root.aria_label(label))
            .children(self.children)
            .child(told(bar, status));
        provide(state, told(root, status))
    }
}

pub struct ProgressLabel {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ProgressLabel);
ndekoui_gpui::default_new!(ProgressLabel);

impl ProgressLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ProgressLabel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProgressLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<ProgressState>(window, cx);
        let text = div()
            .id("progress-label")
            .look(cn([label(), self.look]))
            .children(self.children);
        told(text, state.status)
    }
}

pub struct ProgressValue {
    key: Key,
    look: Look,
}

component!(ProgressValue);
ndekoui_gpui::default_new!(ProgressValue);

impl ProgressValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ProgressValue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<ProgressState>(window, cx);
        let text = div()
            .id("progress-value")
            .look(cn([value(), self.look]))
            .children(state.value_display());
        told(text, state.status)
    }
}
