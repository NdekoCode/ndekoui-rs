use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const NICE_FACTORS: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

/// Whether the element that holds the focus took it from the keyboard.
const KEYBOARD_FOCUS: &str = r#"
const element = document.activeElement;
return element !== null && element.matches(":focus-visible");
"#;

const BUBBLE: &str = "surface-raised flex w-max -translate-y-full flex-col gap-0.5 rounded-lg px-2.5 py-1.5 text-xs whitespace-nowrap";

const BUBBLE_MOTION: &str =
    "origin-bottom transition-[opacity,scale] duration-[125ms] ease-(--ease-out-strong)";

const BUBBLE_HIDDEN: &str = "scale-[0.97] opacity-0";

/// A point in the first or last third of the plot keeps its bubble inside the plot on a phone.
const START_SHARE: f64 = 1.0 / 3.0;

const END_SHARE: f64 = 2.0 / 3.0;

/// The top of a value axis and its round ticks, from zero.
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

/// Columns share the plot equally and a mark sits in the middle of its column.
pub fn column_center_of(index: usize, count: usize) -> f64 {
    let position = index as f64;
    let center = position + 0.5;
    let columns = count as f64;
    center / columns
}

/// A share as a CSS percentage, written as JavaScript writes the number.
pub fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent}%")
}

/// A length as React writes a numeric style: a bare 0, anything else in px.
pub fn px_of(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    format!("{value}px")
}

/// The column at `share` of the plot's width, kept inside the plot.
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

/// The column under the pointer, from the box of the plot.
async fn column_index_from(
    plot: Option<Rc<MountedData>>,
    client_x: f64,
    count: usize,
) -> Option<usize> {
    let plot = plot?;
    let rect = plot.get_client_rect().await.ok()?;
    let offset = client_x - rect.origin.x;
    let share = offset / rect.size.width;
    let index = column_index_at(share, count);
    Some(index)
}

async fn is_keyboard_focus() -> bool {
    let answer = document::eval(KEYBOARD_FOCUS).join::<bool>().await;
    answer.unwrap_or(false)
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

/// One reading position for a chart: the pointer column wins while it is over the plot,
/// the arrow keys move it while the plot has keyboard focus.
#[derive(Clone, Copy, PartialEq)]
pub struct ActiveIndex {
    count: usize,
    shown: usize,
    is_active: bool,
    is_reading_by_keys: bool,
    plot: Signal<Option<Rc<MountedData>>>,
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

    /// The plot hands its `onmounted` event here, so a pointer can be placed in it.
    pub fn mount(&self, event: MountedEvent) {
        let mut plot = self.plot;
        plot.set(Some(event.data()));
    }

    pub fn point_at(&self, event: PointerEvent) {
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        let count = self.count;
        let mut pointer_index = self.pointer_index;
        let mut last_index = self.last_index;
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
        let mut pointer_index = self.pointer_index;
        pointer_index.set(None);
    }

    pub fn focus(&self) {
        let mut key_index = self.key_index;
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
        let mut key_index = self.key_index;
        let mut pointer_index = self.pointer_index;
        key_index.set(None);
        pointer_index.set(None);
    }

    pub fn step(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let mut key_index = self.key_index;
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
        event.prevent_default();
        let mut pointer_index = self.pointer_index;
        let mut last_index = self.last_index;
        pointer_index.set(None);
        key_index.set(Some(next));
        last_index.set(next);
    }
}

pub fn use_active_index(count: usize, default_index: usize) -> ActiveIndex {
    let plot = use_signal(|| None);
    let pointer_index = use_signal(|| None::<usize>);
    let key_index = use_signal(|| None::<usize>);
    let last_index = use_signal(|| default_index);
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

/// Where the value bubble sits against its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleAlign {
    Start,
    Center,
    End,
}

impl BubbleAlign {
    fn class(self) -> &'static str {
        match self {
            Self::Start => "-translate-x-3",
            Self::Center => "-translate-x-1/2",
            Self::End => "-translate-x-[calc(100%-0.75rem)]",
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

fn hidden_class_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "";
    }
    BUBBLE_HIDDEN
}

/// The one value bubble of a chart. It stays mounted so it can fade out where it was.
#[component]
pub fn ChartBubble(
    left: String,
    top: f64,
    align: BubbleAlign,
    is_visible: bool,
    children: Element,
) -> Element {
    let top_px = px_of(top);
    let hidden = hidden_class_of(is_visible);
    let class = cn(&[BUBBLE, BUBBLE_MOTION, align.class(), hidden]);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "pointer-events-none absolute z-10 w-0",
            style: "left:{left};top:{top_px}",
            div { class, {children} }
        }
    }
}
