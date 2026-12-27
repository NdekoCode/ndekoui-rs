use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LayersIcon, RedoIcon, SlidersIcon, UndoIcon};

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
pub fn TopBar(store: Store) -> impl IntoView {
    let cannot_undo = Signal::derive(move || store.with(|studio| !studio.can_undo()));
    let cannot_redo = Signal::derive(move || store.with(|studio| !studio.can_redo()));
    view! {
        <header class="bg-sidebar flex h-12 shrink-0 items-center gap-1 px-2 @5xl:px-3">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="@5xl:hidden"
                attr:aria-label="Open the layers"
                attr:data-sheet-open="layers"
                on_click=move |_: ev::MouseEvent| open_layers(store)
            >
                <LayersIcon />
            </Button>
            <h1 class="min-w-0 flex-1 truncate px-1.5 text-sm font-semibold">
                "Valley walk poster"
            </h1>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Undo"
                disabled=cannot_undo
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.undo())
            >
                <UndoIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Redo"
                disabled=cannot_redo
                on_click=move |_: ev::MouseEvent| act(store, |studio| studio.redo())
            >
                <RedoIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="@5xl:hidden"
                attr:aria-label="Edit the selection"
                attr:data-sheet-open="properties"
                on_click=move |_: ev::MouseEvent| open_panel(store)
            >
                <SlidersIcon />
            </Button>
        </header>
    }
}
