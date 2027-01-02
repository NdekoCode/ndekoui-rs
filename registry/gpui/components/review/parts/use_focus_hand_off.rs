use gpui::FocusHandle;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{CopyValue, use_hook, use_reactive_effect};

/// Gives the focus to the last control of a box when the one that had it is gone.
#[derive(Clone, Copy, PartialEq)]
pub struct FocusHandOff {
    scope: CopyValue<FocusHandle>,
    is_inside: CopyValue<bool>,
    had_focus: CopyValue<bool>,
}

impl FocusHandOff {
    pub fn focus_scope(&self) -> FocusHandle {
        self.scope.get()
    }
    pub fn mark_if_focus_inside(&self) {
        let is_inside = self.is_inside.get();
        self.had_focus.set(is_inside);
    }
    fn give_back(&self) {
        let had_focus = self.had_focus.get();
        self.had_focus.set(false);
        if had_focus {
            page::focus_on("[data-hand-off]");
        }
    }
}

#[track_caller]
pub fn use_focus_hand_off(window: &mut Window, cx: &mut App, phase: String) -> FocusHandOff {
    let made = cx.focus_handle();
    let scope = use_hook(window, cx, || CopyValue::new(made));
    let is_inside = use_hook(window, cx, || CopyValue::new(false));
    let had_focus = use_hook(window, cx, || CopyValue::new(false));
    let handing = FocusHandOff {
        scope,
        is_inside,
        had_focus,
    };
    let holds_focus = scope.get().contains_focused(window, cx);
    is_inside.set(holds_focus);
    use_reactive_effect(window, cx, phase, move |_| handing.give_back());
    handing
}
