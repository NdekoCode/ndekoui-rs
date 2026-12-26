use leptos::prelude::*;
use ndekoui_leptos::cn;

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
fn StageLayer(layer: Layer, editor: RwSignal<Editor>) -> impl IntoView {
    let id = layer.id;
    let is_selected = Memo::new(move |_| editor.with(|editor| editor.selected == Some(id)));
    let scale = scale_look_of(layer.scale);
    let align = align_look_of(layer.align);
    let classes = move || cn(&[LAYER, scale, align, selection_look_of(is_selected.get())]);
    view! {
        <button
            type="button"
            aria-pressed=move || is_selected.get().to_string()
            on:click=move |_| editor.update(|editor| editor.select(id))
            class=classes
        >
            {layer.text}
        </button>
    }
}

fn shown_layers_of(editor: &Editor) -> Vec<Layer> {
    let layers = editor.screen().layers.into_iter();
    layers.filter(|layer| layer.is_visible).collect()
}

#[component]
pub fn Stage(editor: RwSignal<Editor>) -> impl IntoView {
    let shown = Memo::new(move |_| editor.with(shown_layers_of));
    let is_empty = move || shown.with(Vec::is_empty);
    let label = move || format!("Preview of {}", editor.with(|editor| editor.screen().name));
    let layers = move || {
        let shown = shown.get().into_iter();
        shown
            .map(|layer| view! { <StageLayer layer=layer editor=editor /> })
            .collect_view()
    };
    view! {
        <div class=SCREEN role="group" aria-label=label>
            {layers}
            <Show when=is_empty>
                <p class="text-muted-foreground text-center text-[13px] text-balance">
                    "This screen is blank. Show a layer or add one from the list."
                </p>
            </Show>
        </div>
    }
}
