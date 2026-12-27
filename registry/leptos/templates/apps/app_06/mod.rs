pub mod canvas;
pub mod data;
pub mod dom;
pub mod fields;
pub mod layers;
pub mod model;
pub mod properties;
pub mod shape_view;
pub mod store;
pub mod tool_dock;
pub mod top_bar;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::canvas::Canvas;
use self::dom::{focus_later, has_command};
use self::layers::Layers;
use self::model::{Kind, Tool, first_studio};
use self::properties::Properties;
use self::store::{Store, act};
use self::tool_dock::ToolDock;
use self::top_bar::TopBar;

const SHEETS_BELOW_REM: f64 = 64.0;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

fn press_command(store: Store, key: &str, has_shift: bool) -> bool {
    match (key, has_shift) {
        ("z", false) => act(store, |studio| studio.undo()),
        ("z" | "Z", true) => act(store, |studio| studio.redo()),
        ("d", false) => act(store, |studio| studio.duplicate()),
        ("a", false) => act(store, |studio| studio.select_all()),
        _ => return false,
    }
    true
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "v" => act(store, |studio| studio.tool = Tool::Select),
        "r" => act(store, |studio| studio.tool = Tool::Draw(Kind::Rectangle)),
        "o" => act(store, |studio| studio.tool = Tool::Draw(Kind::Ellipse)),
        "g" => act(store, |studio| studio.tool = Tool::Draw(Kind::Triangle)),
        "t" => act(store, |studio| studio.tool = Tool::Draw(Kind::Text)),
        "+" | "=" => act(store, |studio| studio.zoom_by(true)),
        "-" => act(store, |studio| studio.zoom_by(false)),
        "0" => act(store, |studio| studio.is_fitted = true),
        "]" => act(store, |studio| studio.restack(true)),
        "[" => act(store, |studio| studio.restack(false)),
        "Delete" | "Backspace" => act(store, |studio| studio.delete()),
        _ => return false,
    }
    true
}

fn press_key(store: Store, key: &str, has_command: bool, has_shift: bool) -> bool {
    if has_command {
        return press_command(store, key, has_shift);
    }
    press_shortcut(store, key)
}

#[component]
pub fn App06() -> impl IntoView {
    let store: Store = RwSignal::new(first_studio());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let are_layers_shown = Memo::new(move |_| {
        let are_open = store.with(|studio| studio.are_layers_open);
        are_open && is_narrow.get()
    });
    let is_panel_shown = Memo::new(move |_| {
        let is_open = store.with(|studio| studio.is_panel_open);
        is_open && is_narrow.get()
    });
    let is_covered = move || are_layers_shown.get() || is_panel_shown.get();
    let message = Signal::derive(move || store.with(|studio| studio.message.clone()));

    let press = move |event: ev::KeyboardEvent| {
        let has_shift = event.shift_key();
        if press_key(store, &event.key(), has_command(&event), has_shift) {
            event.prevent_default();
        }
    };
    let close_layers = Callback::new(move |()| {
        act(store, |studio| studio.are_layers_open = false);
        focus_later("[data-sheet-open=\"layers\"]");
    });
    let close_panel = Callback::new(move |()| {
        act(store, |studio| studio.is_panel_open = false);
        focus_later("[data-sheet-open=\"properties\"]");
    });

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=is_covered class="flex min-w-0 flex-1 flex-col">
                    <TopBar store=store />
                    <div class="flex min-h-0 flex-1">
                        <aside
                            aria-label="Layers"
                            class="bg-sidebar flex w-56 shrink-0 p-2 @max-5xl:hidden"
                        >
                            <Layers store=store />
                        </aside>
                        <main class="bg-foreground/[0.04] relative flex min-w-0 flex-1 flex-col">
                            <Canvas store=store />
                            <ToolDock store=store />
                        </main>
                        <aside
                            aria-label="Properties"
                            class="bg-sidebar flex w-60 shrink-0 p-2 @max-5xl:hidden"
                        >
                            <Properties store=store />
                        </aside>
                    </div>
                </div>
                <InlineSheet
                    name="layers"
                    label="Layers"
                    close_label="Close the layers"
                    side=InlineSheetSide::Start
                    is_open=are_layers_shown
                    class="@5xl:hidden"
                    panel_class="bg-sidebar gap-1 p-2"
                    on_close=close_layers
                >
                    <Show when=move || is_narrow.get()>
                        <Layers store=store />
                    </Show>
                </InlineSheet>
                <InlineSheet
                    name="properties"
                    label="Properties"
                    close_label="Close the properties"
                    side=InlineSheetSide::Bottom
                    is_open=is_panel_shown
                    class="@5xl:hidden"
                    panel_class="max-h-[70%] p-3"
                    on_close=close_panel
                >
                    <Show when=move || is_narrow.get()>
                        <Properties store=store />
                    </Show>
                </InlineSheet>
                <LiveRegion message=message />
            </div>
        </div>
    }
}
