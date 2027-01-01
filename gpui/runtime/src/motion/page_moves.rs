use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{App, Bounds, FocusHandle, IntoElement, Pixels, Window};

use super::scroll::{ScrollContainer, use_scroll_container};
use crate::probe::probe;
use crate::state::{runtime, spawn, use_drop};
use crate::time::Frames;

thread_local! {
    static PLACES: RefCell<HashMap<String, Bounds<Pixels>>> = RefCell::new(HashMap::new());
    static BOXES: RefCell<HashMap<String, ScrollContainer>> = RefCell::new(HashMap::new());
}

/// A child that lets `reveal_in` and `scroll_to_start` find its parent under this name.
pub fn named_place(id: impl Into<String>) -> impl IntoElement {
    let id = id.into();
    probe(move |bounds, _, _| {
        PLACES.with_borrow_mut(|places| places.insert(id, bounds));
    })
}

/// A scroll box that `reveal_in` and `scroll_to_start` find under this name.
#[track_caller]
pub fn use_named_scroll(window: &mut Window, cx: &mut App, id: &str) -> ScrollContainer {
    let container = use_scroll_container(window, cx);
    let name = id.to_string();
    BOXES.with_borrow_mut(|boxes| boxes.insert(name.clone(), container));
    use_drop(window, cx, move || {
        BOXES.with_borrow_mut(|boxes| {
            let is_ours = boxes.get(&name) == Some(&container);
            if is_ours {
                boxes.remove(&name);
            }
        });
    });
    container
}

/// Gives the focus once the next frame is drawn: `find` can name an element that is about to
/// appear.
pub fn focus_after_draw(find: impl FnOnce() -> Option<FocusHandle> + 'static) {
    let window = runtime::current_window();
    spawn(async move {
        Frames::start().next().await;
        let (Some(window), Some(handle)) = (window, find()) else {
            return;
        };
        let mut app = runtime::app();
        let _ = window.update(&mut app, |_, window, cx| handle.focus(window, cx));
    });
}

struct Gaps {
    above: f64,
    below: f64,
}

fn gaps_of(box_id: &str, id: &str) -> Option<(ScrollContainer, Gaps)> {
    let container = BOXES.with_borrow(|boxes| boxes.get(box_id).copied())?;
    let place = PLACES.with_borrow(|places| places.get(id).copied())?;
    let frame = container.handle().bounds();
    let gaps = Gaps {
        above: f64::from(place.top() - frame.top()),
        below: f64::from(place.bottom() - frame.bottom()),
    };
    Some((container, gaps))
}

/// Scrolls the box just enough to show the element, `gap` px away from the edge.
pub fn reveal_in(box_id: &str, id: &str, gap: f64) {
    let box_id = box_id.to_string();
    let id = id.to_string();
    spawn(async move {
        Frames::start().next().await;
        let Some((container, gaps)) = gaps_of(&box_id, &id) else {
            return;
        };
        let above = gaps.above - gap;
        let below = gaps.below + gap;
        let top = container.scroll_top();
        if above < 0.0 {
            container.scroll_to_top(top + above);
        } else if below > 0.0 {
            container.scroll_to_top(top + below);
        }
    });
}

/// Brings the element to the top of the box, `gap` px under its edge.
pub fn scroll_to_start(box_id: &str, id: &str, gap: f64) {
    let Some((container, gaps)) = gaps_of(box_id, id) else {
        return;
    };
    let top = container.scroll_top() + gaps.above;
    container.glide_to_top(top - gap);
}
