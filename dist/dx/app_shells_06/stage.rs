use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::model::{Align, Editor, Layer, Scale};

const SCREEN: &str = "bg-card hairline-ring ring-border @container/screen mx-auto flex aspect-video w-full max-w-3xl flex-col justify-center gap-1 rounded-xl p-[5%] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LAYER: &str = "focus-visible:ring-ring/25 w-full cursor-pointer rounded-md px-2 py-1 outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px]";

fn scale_look_of(scale: Scale) -> &'static str {
    match scale {
        Scale::Small => "text-xs @lg/screen:text-sm",
        Scale::Medium => "text-sm @lg/screen:text-xl",
        Scale::Large => "text-xl font-semibold text-balance @lg/screen:text-4xl",
    }
}

fn align_look_of(align: Align) -> &'static str {
    match align {
        Align::Start => "text-left",
        Align::Middle => "text-center",
        Align::End => "text-right",
    }
}

fn selection_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "ring-primary bg-primary/5 ring-2";
    }
    "hover:bg-foreground/[0.04]"
}

#[component]
fn StageLayer(layer: Layer, editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let id = layer.id;
    let is_selected = editor.read().selected == Some(id);
    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_selected}",
            onclick: move |_| editor.write().select(id),
            class: cn(
                &[
                    LAYER,
                    scale_look_of(layer.scale),
                    align_look_of(layer.align),
                    selection_look_of(is_selected),
                ],
            ),
            "{layer.text}"
        }
    }
}

#[component]
pub fn Stage(editor: Signal<Editor>) -> Element {
    let screen = editor.read().screen();
    let layers = screen.layers.into_iter();
    let shown: Vec<Layer> = layers.filter(|layer| layer.is_visible).collect();
    let is_empty = shown.is_empty();
    rsx! {
        div { class: SCREEN, role: "group", aria_label: "Preview of {screen.name}",
            for layer in shown {
                StageLayer { key: "{layer.id}", layer, editor }
            }
            if is_empty {
                p { class: "text-muted-foreground text-center text-[13px] text-balance",
                    "This screen is blank. Show a layer or add one from the list."
                }
            }
        }
    }
}
