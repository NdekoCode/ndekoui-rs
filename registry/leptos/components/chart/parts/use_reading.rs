#![allow(
    dead_code,
    reason = "each chart uses only some of the reading handlers"
)]

use leptos::ev::{FocusEvent, KeyboardEvent, MouseEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;

use super::scale::{clamp_index, column_index_at};

const FOCUS_VISIBLE: &str = ":focus-visible";

/// Where the column under the pointer is, from the box of the element the handler sits on.
fn column_index_from(event: &MouseEvent, count: usize) -> usize {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return 0;
    };
    let rect = element.get_bounding_client_rect();
    let offset = event.client_x() as f64 - rect.left();
    let ratio = offset / rect.width();
    column_index_at(ratio, count)
}

pub fn stepped_index_of(key: &str, current: usize, count: usize) -> Option<usize> {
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

pub fn active_index_of(is_active: bool, shown_index: usize) -> Option<usize> {
    if is_active {
        return Some(shown_index);
    }
    None
}

/// A reading is said aloud only while the arrow keys move it: a pointer and a demonstration stay silent.
pub fn reading_aloud(is_reading_by_keys: bool, reading: String) -> String {
    if is_reading_by_keys {
        return reading;
    }
    String::new()
}

fn is_select_key(key: &str) -> bool {
    let is_enter = key == "Enter";
    let is_space = key == " ";
    is_enter || is_space
}

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let target = event.current_target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    element.matches(FOCUS_VISIBLE).unwrap_or(false)
}

/// One reading position for a plot that is one tab stop. The pointer wins while it is over the
/// plot, then the arrow keys, then the position a demonstration points at. A reading that opens
/// appears in place; one that moves glides, which `is_gliding` tells the readout.
#[derive(Clone, Copy)]
pub struct Reading {
    count: Signal<usize>,
    pointer_index: RwSignal<Option<usize>>,
    key_index: RwSignal<Option<usize>>,
    last_index: RwSignal<usize>,
    gliding: RwSignal<bool>,
    on_select: Option<Callback<usize>>,
    active_index: Memo<Option<usize>>,
    shown: Memo<usize>,
}

impl Reading {
    pub fn shown_index(&self) -> usize {
        self.shown.get()
    }

    pub fn is_active(&self) -> bool {
        let active_index = self.active_index.get();
        active_index.is_some()
    }

    pub fn is_gliding(&self) -> bool {
        self.gliding.get()
    }

    pub fn is_pointing(&self) -> bool {
        let pointer_index = self.pointer_index.get();
        pointer_index.is_some()
    }

    pub fn is_reading_by_keys(&self) -> bool {
        let key_index = self.key_index.get();
        key_index.is_some()
    }

    fn is_pointing_now(&self) -> bool {
        let pointer_index = self.pointer_index.get_untracked();
        pointer_index.is_some()
    }

    pub fn point_at(&self, event: &PointerEvent) {
        let count = self.count.get_untracked();
        let index = column_index_from(event, count);
        let is_pointing = self.is_pointing_now();
        self.gliding.set(is_pointing);
        self.pointer_index.set(Some(index));
        self.last_index.set(index);
    }

    /// `None` when the pointer is over the plot and on no mark.
    pub fn point_to(&self, index: Option<usize>) {
        let Some(index) = index else {
            self.pointer_index.set(None);
            return;
        };
        let is_pointing = self.is_pointing_now();
        self.gliding.set(is_pointing);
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
        let shown_index = self.shown.get_untracked();
        self.gliding.set(false);
        self.key_index.set(Some(shown_index));
    }

    pub fn blur(&self) {
        self.key_index.set(None);
        self.pointer_index.set(None);
    }

    pub fn press_key(&self, event: &KeyboardEvent) {
        let key = event.key();
        if key == "Escape" {
            self.key_index.set(None);
            return;
        }
        let shown_index = self.shown.get_untracked();
        if is_select_key(&key) {
            let Some(on_select) = self.on_select else {
                return;
            };
            event.prevent_default();
            self.key_index.set(Some(shown_index));
            on_select.run(shown_index);
            return;
        }
        let count = self.count.get_untracked();
        let next = stepped_index_of(&key, shown_index, count);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        let active_index = self.active_index.get_untracked();
        self.gliding.set(active_index.is_some());
        self.pointer_index.set(None);
        self.key_index.set(Some(next));
        self.last_index.set(next);
    }

    pub fn click(&self, event: &MouseEvent) {
        let Some(on_select) = self.on_select else {
            return;
        };
        let count = self.count.get_untracked();
        let index = column_index_from(event, count);
        on_select.run(index);
    }
}

/// The reading of a plot: `count` positions from left to right, `default_index` where it opens the
/// first time the plot takes keyboard focus, `guide_index` a position shown from outside while
/// nobody reads the plot, and `on_select` for Enter, Space or a click on a position.
pub fn use_reading(
    count: Signal<usize>,
    default_index: usize,
    guide_index: Signal<Option<usize>>,
    on_select: Option<Callback<usize>>,
) -> Reading {
    let pointer_index = RwSignal::new(None::<usize>);
    let key_index = RwSignal::new(None::<usize>);
    let last_index = RwSignal::new(default_index);
    let gliding = RwSignal::new(false);
    let active_index = Memo::new(move |_| {
        let pointer = pointer_index.get();
        let key = key_index.get();
        let guide = guide_index.get();
        pointer.or(key).or(guide)
    });
    let shown = Memo::new(move |_| {
        let active = active_index.get();
        let last = last_index.get();
        let wanted = active.unwrap_or(last);
        let highest_index = count.get().saturating_sub(1);
        clamp_index(wanted, 0, highest_index)
    });
    // A new guide moves the last position with it, and glides when it follows another guide.
    Effect::watch(
        move || guide_index.get(),
        move |guide, seen, _| {
            let Some(seen) = seen else {
                return;
            };
            let was_guided = seen.is_some();
            let is_guided = guide.is_some();
            let glides = was_guided && is_guided;
            gliding.set(glides);
            let Some(guide) = guide else {
                return;
            };
            last_index.set(*guide);
        },
        false,
    );
    Reading {
        count,
        pointer_index,
        key_index,
        last_index,
        gliding,
        on_select,
        active_index,
        shown,
    }
}
