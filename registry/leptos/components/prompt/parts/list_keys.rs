//! The keys of a list of options, each pressed down as a demonstration
//! uses it.

use leptos::prelude::*;
use ndekoui_leptos::cn;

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

/// The keys that move, pick, jump and close, with the one a demonstration
/// holds down shown pressed.
#[component]
pub fn ListKeys(
    /// The key a demonstration is holding down.
    #[prop(into)]
    pressed: Signal<Option<ListKey>>,
    /// Adds Tab, for a list that has groups to jump between.
    #[prop(into, optional)]
    has_groups: Signal<bool>,
    #[prop(default = "picks")] enter_label: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let class_for = move |key: ListKey| {
        let is_pressed = pressed.get() == Some(key);
        cn(&[KEY_MOTION, pressed_of(is_pressed)])
    };
    let move_class = Signal::derive(move || class_for(ListKey::Move));
    let enter_class = Signal::derive(move || class_for(ListKey::Enter));
    let tab_class = Signal::derive(move || class_for(ListKey::Tab));
    let escape_class = Signal::derive(move || class_for(ListKey::Escape));
    let classes = cn(&[KEYS, class]);
    let tab_key = move || {
        has_groups.get().then(|| {
            view! {
                <span class="inline-flex items-center gap-1">
                    <Kbd class=tab_class>"Tab"</Kbd>
                    " next group"
                </span>
            }
        })
    };
    view! {
        <p class=classes>
            <span class="inline-flex items-center gap-1">
                <KbdGroup attr:aria-hidden="true">
                    <Kbd class=move_class>"↑"</Kbd>
                    <Kbd class=move_class>"↓"</Kbd>
                </KbdGroup>
                <span class="sr-only">"Up and Down arrows"</span>
                "move"
            </span>
            <span class="inline-flex items-center gap-1">
                <Kbd class=enter_class>"Enter"</Kbd>
                " "
                {enter_label}
            </span>
            {tab_key}
            <span class="inline-flex items-center gap-1">
                <Kbd class=escape_class>"Esc"</Kbd>
                " closes"
            </span>
        </p>
    }
}
