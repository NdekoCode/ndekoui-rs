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

use dioxus::prelude::*;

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

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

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
pub fn App06() -> Element {
    let store: Store = use_signal(first_studio);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let is_narrow = narrow.is_narrow();
    let are_layers_shown = is_narrow && store.read().are_layers_open;
    let is_panel_shown = is_narrow && store.read().is_panel_open;
    let is_covered = are_layers_shown || is_panel_shown;
    let message = store.read().message.clone();

    let press = move |event: KeyboardEvent| {
        let has_shift = event.modifiers().shift();
        let key = event.key().to_string();
        if press_key(store, &key, has_command(&event), has_shift) {
            event.prevent_default();
        }
    };
    let close_layers = move |()| {
        act(store, |studio| studio.are_layers_open = false);
        focus_later("[data-sheet-open=\"layers\"]");
    };
    let close_panel = move |()| {
        act(store, |studio| studio.is_panel_open = false);
        focus_later("[data-sheet-open=\"properties\"]");
    };

    rsx! {
        div {
            class: ROOT,
            tabindex: "-1",
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: press,
            div { class: "relative flex h-full overflow-hidden",
                div { inert: inert_of(is_covered), class: "flex min-w-0 flex-1 flex-col",
                    TopBar { store }
                    div { class: "flex min-h-0 flex-1",
                        aside {
                            aria_label: "Layers",
                            class: "bg-sidebar flex w-56 shrink-0 p-2 @max-5xl:hidden",
                            Layers { store }
                        }
                        main { class: "bg-foreground/[0.04] relative flex min-w-0 flex-1 flex-col",
                            Canvas { store }
                            ToolDock { store }
                        }
                        aside {
                            aria_label: "Properties",
                            class: "bg-sidebar flex w-60 shrink-0 p-2 @max-5xl:hidden",
                            Properties { store }
                        }
                    }
                }
                InlineSheet {
                    name: "layers",
                    label: "Layers",
                    close_label: "Close the layers",
                    side: InlineSheetSide::Start,
                    is_open: are_layers_shown,
                    class: "@5xl:hidden",
                    panel_class: "bg-sidebar gap-1 p-2",
                    on_close: close_layers,
                    if is_narrow {
                        Layers { store }
                    }
                }
                InlineSheet {
                    name: "properties",
                    label: "Properties",
                    close_label: "Close the properties",
                    side: InlineSheetSide::Bottom,
                    is_open: is_panel_shown,
                    class: "@5xl:hidden",
                    panel_class: "max-h-[70%] p-3",
                    on_close: close_panel,
                    if is_narrow {
                        Properties { store }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
