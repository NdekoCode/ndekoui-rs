use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, KeyboardEvent, PointerEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Rest,
    Hover,
    Press,
}

const PRESS_KEYS: [&str; 2] = [" ", "Enter"];

const TOUCH: &str = "touch";

const FOCUS_VISIBLE: &str = ":focus-visible";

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

fn is_keyboard_focus(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    element.matches(FOCUS_VISIBLE).unwrap_or(false)
}

#[derive(Clone, Copy)]
pub struct PoseHandlers {
    is_hovered: RwSignal<bool>,
    is_focused: RwSignal<bool>,
    is_pressed: RwSignal<bool>,
}

impl PoseHandlers {
    pub fn pose(&self) -> Signal<Pose> {
        let is_hovered = self.is_hovered;
        let is_focused = self.is_focused;
        let is_pressed = self.is_pressed;
        Signal::derive(move || {
            let is_reached = is_hovered.get() || is_focused.get();
            pose_of(is_pressed.get(), is_reached)
        })
    }

    pub fn hover_starts(&self, event: &PointerEvent) {
        let is_touch = event.pointer_type() == TOUCH;
        if !is_touch {
            self.is_hovered.set(true);
        }
    }

    pub fn hover_ends(&self) {
        self.is_hovered.set(false);
        self.is_pressed.set(false);
    }

    pub fn pointer_presses(&self) {
        self.is_pressed.set(true);
    }

    pub fn pointer_releases(&self) {
        self.is_pressed.set(false);
    }

    pub fn focus_starts(&self, event: &FocusEvent) {
        let is_keyboard = is_keyboard_focus(event);
        if is_keyboard {
            self.is_focused.set(true);
        }
    }

    pub fn focus_ends(&self) {
        self.is_focused.set(false);
        self.is_pressed.set(false);
    }

    pub fn key_presses(&self, event: &KeyboardEvent) {
        let key = event.key();
        if is_press_key(&key) {
            self.is_pressed.set(true);
        }
    }

    pub fn key_releases(&self, event: &KeyboardEvent) {
        let key = event.key();
        if is_press_key(&key) {
            self.is_pressed.set(false);
        }
    }
}

pub fn use_pose() -> PoseHandlers {
    let is_hovered = RwSignal::new(false);
    let is_focused = RwSignal::new(false);
    let is_pressed = RwSignal::new(false);
    PoseHandlers {
        is_hovered,
        is_focused,
        is_pressed,
    }
}
