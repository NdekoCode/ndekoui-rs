#![allow(
    dead_code,
    reason = "each chart uses only some of the reading handlers"
)]

use std::rc::Rc;

use dioxus::prelude::*;

use super::scale::{clamp_index, column_index_at};

/// Whether the element that holds the focus took it from the keyboard.
const KEYBOARD_FOCUS: &str = r#"
const element = document.activeElement;
return element !== null && element.matches(":focus-visible");
"#;

/// Where the column under the pointer is, from the box of the plot.
async fn column_index_from(
    plot: Option<Rc<MountedData>>,
    client_x: f64,
    count: usize,
) -> Option<usize> {
    let plot = plot?;
    let rect = plot.get_client_rect().await.ok()?;
    let offset = client_x - rect.origin.x;
    let ratio = offset / rect.size.width;
    let index = column_index_at(ratio, count);
    Some(index)
}

async fn is_keyboard_focus() -> bool {
    let answer = document::eval(KEYBOARD_FOCUS).join::<bool>().await;
    answer.unwrap_or(false)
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

/// A new guide glides when it follows another guide; otherwise the glide is the one last set.
fn gliding_of(
    has_new_guide: bool,
    seen: Option<usize>,
    guide: Option<usize>,
    gliding: bool,
) -> bool {
    if !has_new_guide {
        return gliding;
    }
    let was_guided = seen.is_some();
    let is_guided = guide.is_some();
    was_guided && is_guided
}

/// A new guide moves the last position with it.
fn last_of(has_new_guide: bool, guide: Option<usize>, last: usize) -> usize {
    if !has_new_guide {
        return last;
    }
    guide.unwrap_or(last)
}

/// One reading position for a plot that is one tab stop. The pointer wins while it is over the
/// plot, then the arrow keys, then the position a demonstration points at. A reading that opens
/// appears in place; one that moves glides, which `is_gliding` tells the readout.
#[derive(Clone, Copy, PartialEq)]
pub struct Reading {
    count: usize,
    shown: usize,
    active: Option<usize>,
    gliding_now: bool,
    plot: Signal<Option<Rc<MountedData>>>,
    pointer_index: Signal<Option<usize>>,
    key_index: Signal<Option<usize>>,
    last_index: Signal<usize>,
    gliding: Signal<bool>,
    on_select: Option<Callback<usize>>,
}

impl Reading {
    pub fn shown_index(&self) -> usize {
        self.shown
    }

    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    pub fn is_gliding(&self) -> bool {
        self.gliding_now
    }

    pub fn is_pointing(&self) -> bool {
        let pointer_index = self.pointer_index;
        pointer_index().is_some()
    }

    pub fn is_reading_by_keys(&self) -> bool {
        let key_index = self.key_index;
        key_index().is_some()
    }

    /// The plot hands its `onmounted` event here, so a pointer can be placed in it.
    pub fn mount(&self, event: MountedEvent) {
        let mut plot = self.plot;
        plot.set(Some(event.data()));
    }

    fn point_at_index(&self, index: usize) {
        let mut gliding = self.gliding;
        let mut pointer_index = self.pointer_index;
        let mut last_index = self.last_index;
        let is_pointing = self.pointer_index.peek().is_some();
        gliding.set(is_pointing);
        pointer_index.set(Some(index));
        last_index.set(index);
    }

    pub fn point_at(&self, event: PointerEvent) {
        let reading = *self;
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        spawn(async move {
            let index = column_index_from(plot, client_x, reading.count).await;
            let Some(index) = index else {
                return;
            };
            reading.point_at_index(index);
        });
    }

    /// `None` when the pointer is over the plot and on no mark.
    pub fn point_to(&self, index: Option<usize>) {
        let Some(index) = index else {
            let mut pointer_index = self.pointer_index;
            pointer_index.set(None);
            return;
        };
        self.point_at_index(index);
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
        let mut gliding = self.gliding;
        let mut key_index = self.key_index;
        let shown = self.shown;
        spawn(async move {
            let is_keyboard = is_keyboard_focus().await;
            if !is_keyboard {
                return;
            }
            gliding.set(false);
            key_index.set(Some(shown));
        });
    }

    pub fn blur(&self) {
        let mut key_index = self.key_index;
        let mut pointer_index = self.pointer_index;
        key_index.set(None);
        pointer_index.set(None);
    }

    pub fn press_key(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        let mut key_index = self.key_index;
        if key == "Escape" {
            key_index.set(None);
            return;
        }
        if is_select_key(&key) {
            let Some(on_select) = self.on_select else {
                return;
            };
            event.prevent_default();
            key_index.set(Some(self.shown));
            on_select.call(self.shown);
            return;
        }
        let next = stepped_index_of(&key, self.shown, self.count);
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        let mut gliding = self.gliding;
        let mut pointer_index = self.pointer_index;
        let mut last_index = self.last_index;
        gliding.set(self.active.is_some());
        pointer_index.set(None);
        key_index.set(Some(next));
        last_index.set(next);
    }

    pub fn click(&self, event: MouseEvent) {
        let Some(on_select) = self.on_select else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let plot = self.plot.peek().clone();
        let count = self.count;
        spawn(async move {
            let index = column_index_from(plot, client_x, count).await;
            let Some(index) = index else {
                return;
            };
            on_select.call(index);
        });
    }
}

/// The reading of a plot: `count` positions from left to right, `default_index` where it opens the
/// first time the plot takes keyboard focus, `guide_index` a position shown from outside while
/// nobody reads the plot, and `on_select` for Enter, Space or a click on a position.
pub fn use_reading(
    count: usize,
    default_index: usize,
    guide_index: Option<usize>,
    on_select: Option<Callback<usize>>,
) -> Reading {
    let plot = use_signal(|| None);
    let pointer_index = use_signal(|| None::<usize>);
    let key_index = use_signal(|| None::<usize>);
    let mut last_index = use_signal(|| default_index);
    let mut gliding = use_signal(|| false);
    let mut seen_guide = use_signal(|| guide_index);
    let seen = *seen_guide.peek();
    let has_new_guide = seen != guide_index;
    let gliding_now = gliding_of(has_new_guide, seen, guide_index, gliding());
    let last = last_of(has_new_guide, guide_index, last_index());
    use_effect(use_reactive((&guide_index,), move |(guide_index,)| {
        let seen = *seen_guide.peek();
        if seen == guide_index {
            return;
        }
        let glides = gliding_of(true, seen, guide_index, false);
        seen_guide.set(guide_index);
        gliding.set(glides);
        let Some(guide) = guide_index else {
            return;
        };
        last_index.set(guide);
    }));
    let pointer = pointer_index();
    let key = key_index();
    let active = pointer.or(key).or(guide_index);
    let wanted = active.unwrap_or(last);
    let highest_index = count.saturating_sub(1);
    let shown = clamp_index(wanted, 0, highest_index);
    Reading {
        count,
        shown,
        active,
        gliding_now,
        plot,
        pointer_index,
        key_index,
        last_index,
        gliding,
        on_select,
    }
}
