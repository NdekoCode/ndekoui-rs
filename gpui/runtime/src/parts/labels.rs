//! The controls that a label can name, by their id: a press on the label acts on the control.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{App, FocusHandle, SharedString, Window};

use crate::control::Act;
use crate::state::use_drop;

thread_local! {
    static CONTROLS: RefCell<HashMap<SharedString, Act>> = RefCell::default();
    static FOCUSES: RefCell<HashMap<SharedString, FocusHandle>> = RefCell::default();
}

/// Lets `focus_handle_of` find a control by its id. The control calls this on each draw.
#[track_caller]
pub fn name_focus(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<SharedString>,
    handle: &FocusHandle,
) {
    let id = id.into();
    let handle = handle.clone();
    FOCUSES.with_borrow_mut(|focuses| focuses.insert(id.clone(), handle));
    use_drop(window, cx, move || {
        FOCUSES.with_borrow_mut(|focuses| focuses.remove(&id));
    });
}

pub fn focus_handle_of(id: &str) -> Option<FocusHandle> {
    FOCUSES.with_borrow(|focuses| focuses.get(id).cloned())
}

/// A press on the label written for `id` runs `act`: a field takes the focus, a checkbox changes.
/// The control calls this on each draw.
#[track_caller]
pub fn use_labelled(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<SharedString>,
    act: impl Fn(&mut Window, &mut App) + 'static,
) {
    let id = id.into();
    let act: Act = Rc::new(act);
    CONTROLS.with_borrow_mut(|controls| controls.insert(id.clone(), act));
    use_drop(window, cx, move || {
        CONTROLS.with_borrow_mut(|controls| controls.remove(&id));
    });
}

/// Tells whether a control has this id.
pub fn press_control(id: &SharedString, window: &mut Window, cx: &mut App) -> bool {
    let act = CONTROLS.with_borrow(|controls| controls.get(id).cloned());
    let Some(act) = act else {
        return false;
    };
    act(window, cx);
    true
}
