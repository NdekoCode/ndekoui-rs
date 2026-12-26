use dioxus::prelude::*;
use ndekoui_dioxus::aria_interactions::{FocusRing, use_focus_ring};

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
            let mut is_hovered = self.is_hovered;
            is_hovered.set(true);
        }
    }

    pub fn hover_ends(&self) {
        let mut is_hovered = self.is_hovered;
        is_hovered.set(false);
        let mut is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn pointer_presses(&self) {
        let mut is_pressed = self.is_pressed;
        is_pressed.set(true);
    }

    pub fn pointer_releases(&self) {
        let mut is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn focus_starts(&self) {
        self.focus.focus();
    }

    pub fn focus_ends(&self) {
        self.focus.blur();
        let mut is_pressed = self.is_pressed;
        is_pressed.set(false);
    }

    pub fn key_presses(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        if is_press_key(&key) {
            let mut is_pressed = self.is_pressed;
            is_pressed.set(true);
        }
    }

    pub fn key_releases(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        if is_press_key(&key) {
            let mut is_pressed = self.is_pressed;
            is_pressed.set(false);
        }
    }
}

pub fn use_pose() -> PoseHandlers {
    let is_hovered = use_signal(|| false);
    let is_pressed = use_signal(|| false);
    let focus = use_focus_ring();
    PoseHandlers {
        is_hovered,
        is_pressed,
        focus,
    }
}
