use leptos::ev::{FocusEvent, KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;

const NICE_FACTORS: [f64; 4] = [1.0, 2.0, 5.0, 10.0];

const FOCUS_VISIBLE: &str = ":focus-visible";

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

/// The column under the pointer, from the box of the element the handler sits on.
fn column_index_at(event: &PointerEvent, count: usize) -> usize {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return 0;
    };
    let rect = element.get_bounding_client_rect();
    let client_x = f64::from(event.client_x());
    let offset = client_x - rect.left();
    let share = offset / rect.width();
    let columns = count as f64;
    let scaled = share * columns;
    let raw_index = scaled.floor();
    let last_column = count.saturating_sub(1);
    let last_index = last_column as f64;
    let clamped_high = raw_index.min(last_index);
    let clamped = clamped_high.max(0.0);
    clamped as usize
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

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    element.matches(FOCUS_VISIBLE).unwrap_or(false)
}

/// One reading position for a chart: the pointer column wins while it is over the plot,
/// the arrow keys move it while the plot has keyboard focus.
#[derive(Clone, Copy)]
pub struct ActiveIndex {
    count: Signal<usize>,
    pointer_index: RwSignal<Option<usize>>,
    key_index: RwSignal<Option<usize>>,
    last_index: RwSignal<usize>,
}

impl ActiveIndex {
    fn active_index(&self) -> Option<usize> {
        let pointer = self.pointer_index.get();
        let key = self.key_index.get();
        pointer.or(key)
    }

    pub fn shown_index(&self) -> usize {
        let active = self.active_index();
        let last = self.last_index.get();
        let wanted = active.unwrap_or(last);
        let count = self.count.get();
        let highest_index = count.saturating_sub(1);
        wanted.min(highest_index)
    }

    pub fn is_active(&self) -> bool {
        let active = self.active_index();
        active.is_some()
    }

    pub fn is_reading_by_keys(&self) -> bool {
        let key = self.key_index.get();
        key.is_some()
    }

    pub fn point_at(&self, event: &PointerEvent) {
        let count = self.count.get_untracked();
        let index = column_index_at(event, count);
        self.pointer_index.set(Some(index));
        self.last_index.set(index);
    }

    pub fn leave(&self, event: &PointerEvent) {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            self.pointer_index.set(None);
        }
    }

    pub fn focus(&self, event: &FocusEvent) {
        let is_keyboard = is_keyboard_focus(event);
        if !is_keyboard {
            return;
        }
        let last = self.last_index.get_untracked();
        self.key_index.set(Some(last));
    }

    pub fn blur(&self) {
        self.key_index.set(None);
        self.pointer_index.set(None);
    }

    pub fn step(&self, event: &KeyboardEvent) {
        let key = event.key();
        if key == "Escape" {
            self.key_index.set(None);
            return;
        }
        let key_index = self.key_index.get_untracked();
        let last = self.last_index.get_untracked();
        let current = key_index.unwrap_or(last);
        let count = self.count.get_untracked();
        let next = stepped_index_of(&key, current, count);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        self.pointer_index.set(None);
        self.key_index.set(Some(next));
        self.last_index.set(next);
    }
}

pub fn use_active_index(count: Signal<usize>, default_index: usize) -> ActiveIndex {
    ActiveIndex {
        count,
        pointer_index: RwSignal::new(None),
        key_index: RwSignal::new(None),
        last_index: RwSignal::new(default_index),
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
    #[prop(into)] left: Signal<String>,
    #[prop(into)] top: Signal<f64>,
    #[prop(into)] align: Signal<BubbleAlign>,
    #[prop(into)] is_visible: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let position = move || {
        let left = left.get();
        let top = px_of(top.get());
        format!("left:{left};top:{top}")
    };
    let class = move || {
        let align = align.get();
        let hidden = hidden_class_of(is_visible.get());
        cn(&[BUBBLE, BUBBLE_MOTION, align.class(), hidden])
    };
    view! {
        <div aria-hidden="true" class="pointer-events-none absolute z-10 w-0" style=position>
            <div class=class>{children()}</div>
        </div>
    }
}
