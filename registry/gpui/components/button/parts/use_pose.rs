use gpui::KeyDownEvent;
use ndekoui_gpui::aria_interactions::{FocusRing, use_focus_ring};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Rest,
    Hover,
    Press,
}

const PRESS_KEYS: [&str; 2] = [" ", "Enter"];

const TOUCH: &str = "touch";

fn pose_of(is_pressed: bool, is_reached: bool) -> Pose {
    if is_pressed {
        return Pose::Press;
    }
    if is_reached {
        return Pose::Hover;
    }
    Pose::Rest
}

fn is_press_key(key: &str) -> bool {
    PRESS_KEYS.contains(&key)
}

#[derive(Clone, Copy)]
pub struct PoseHandlers {
    is_hovered: Signal<bool>,
    is_pressed: Signal<bool>,
    focus: FocusRing,
}

impl PoseHandlers {
    pub fn pose(&self) -> Pose {
        let is_hovered = self.is_hovered;
        let is_pressed = self.is_pressed;
        let is_keyboard_focus = self.focus.is_focus_visible();
        let is_reached = is_hovered() || is_keyboard_focus;
        pose_of(is_pressed(), is_reached)
    }

    pub fn hover_starts(&self, event: PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            let is_hovered = self.is_hovered;
            is_hovered.set(true);
        }
    }

    pub fn hover_ends(&self) {
        let is_hovered = self.is_hovered;
        is_hovered.set(false);
        let is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn pointer_presses(&self) {
        let is_pressed = self.is_pressed;
        is_pressed.set(true);
    }

    pub fn pointer_releases(&self) {
        let is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn focus_starts(&self) {
        self.focus.focus();
    }

    pub fn focus_ends(&self) {
        self.focus.blur();
        let is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn key_presses(&self, event: KeyDownEvent) {
        let key = html::key_of(&event).to_string();
        if is_press_key(&key) {
            let is_pressed = self.is_pressed;
            is_pressed.set(true);
        }
    }

    pub fn key_releases(&self, event: KeyDownEvent) {
        let key = html::key_of(&event).to_string();
        if is_press_key(&key) {
            let is_pressed = self.is_pressed;
            is_pressed.set(false);
        }
    }
}

#[track_caller]
pub fn use_pose(window: &mut Window, cx: &mut App) -> PoseHandlers {
    let is_hovered = use_signal(window, cx, || false);
    let is_pressed = use_signal(window, cx, || false);
    let focus = use_focus_ring(window, cx);
    PoseHandlers {
        is_hovered,
        is_pressed,
        focus,
    }
}
