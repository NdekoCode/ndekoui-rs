use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LayersIcon, RedoIcon, SlidersIcon, UndoIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::dom::focus_later;
use super::store::{Store, act};

fn open_layers(store: Store) {
    act(store, |studio| studio.are_layers_open = true);
    focus_later("[data-sheet-close=\"layers\"]");
}

fn open_panel(store: Store) {
    act(store, |studio| studio.is_panel_open = true);
    focus_later("[data-sheet-close=\"properties\"]");
}

#[component]
pub fn TopBar(store: Store) -> Element {
    let studio = store.read();
    rsx! {
        header { class: "bg-sidebar flex h-12 shrink-0 items-center gap-1 px-2 @5xl:px-3",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "@5xl:hidden",
                aria_label: "Open the layers",
                "data-sheet-open": "layers",
                onclick: move |_| open_layers(store),
                LayersIcon {}
            }
            h1 { class: "min-w-0 flex-1 truncate px-1.5 text-sm font-semibold", "Valley walk poster" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Undo",
                disabled: !studio.can_undo(),
                onclick: move |_| act(store, |studio| studio.undo()),
                UndoIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Redo",
                disabled: !studio.can_redo(),
                onclick: move |_| act(store, |studio| studio.redo()),
                RedoIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "@5xl:hidden",
                aria_label: "Edit the selection",
                "data-sheet-open": "properties",
                onclick: move |_| open_panel(store),
                SlidersIcon {}
            }
        }
    }
}
