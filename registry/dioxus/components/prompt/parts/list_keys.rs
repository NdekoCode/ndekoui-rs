//! The keys of a list of options, each pressed down as a demonstration
//! uses it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::kbd::{Kbd, KbdGroup};

#[derive(Clone, Copy, PartialEq)]
pub enum ListKey {
    Move,
    Enter,
    Tab,
    Escape,
}

const KEY_MOTION: &str = "transition-[scale,background-color,color] duration-150";

const PRESSED: &str = "scale-90 bg-primary/15 text-primary-ink";

const KEYS: &str = "text-muted-foreground flex flex-wrap items-center gap-x-3 gap-y-1 text-xs";

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED;
    }
    ""
}

fn key_class_of(pressed: Option<ListKey>, key: ListKey) -> String {
    let is_pressed = pressed == Some(key);
    cn(&[KEY_MOTION, pressed_of(is_pressed)])
}

/// The keys that move, pick, jump and close, with the one a demonstration
/// holds down shown pressed.
#[component]
pub fn ListKeys(
    /// The key a demonstration is holding down.
    pressed: Option<ListKey>,
    /// Adds Tab, for a list that has groups to jump between.
    #[props(default)]
    has_groups: bool,
    #[props(default = "picks")] enter_label: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let move_class = key_class_of(pressed, ListKey::Move);
    let enter_class = key_class_of(pressed, ListKey::Enter);
    let tab_class = key_class_of(pressed, ListKey::Tab);
    let escape_class = key_class_of(pressed, ListKey::Escape);
    let classes = cn(&[KEYS, class]);
    rsx! {
        p { class: classes,
            span { class: "inline-flex items-center gap-1",
                KbdGroup { "aria-hidden": "true",
                    Kbd { class: move_class.clone(), "↑" }
                    Kbd { class: move_class, "↓" }
                }
                span { class: "sr-only", "Up and Down arrows" }
                "move"
            }
            span { class: "inline-flex items-center gap-1",
                Kbd { class: enter_class, "Enter" }
                " {enter_label}"
            }
            if has_groups {
                span { class: "inline-flex items-center gap-1",
                    Kbd { class: tab_class, "Tab" }
                    " next group"
                }
            }
            span { class: "inline-flex items-center gap-1",
                Kbd { class: escape_class, "Esc" }
                " closes"
            }
        }
    }
}
