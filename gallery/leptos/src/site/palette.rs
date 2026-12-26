use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::StorageEvent;

use crate::themes::model::palette::Palette;
use crate::themes::model::presets::preset_rules;

const STORAGE_KEY: &str = "palette";

const SCOPE_ATTRIBUTE: &str = "data-theme";

#[derive(Clone, Copy)]
pub struct PagePalette {
    shown: RwSignal<Palette>,
}

impl PagePalette {
    pub fn current(self) -> Palette {
        self.shown.get()
    }

    pub fn current_untracked(self) -> Palette {
        self.shown.get_untracked()
    }

    pub fn choose(self, palette: Palette) {
        store_palette(palette);
        self.shown.set(palette);
    }
}

fn stored_palette() -> Palette {
    let storage = window().local_storage().ok().flatten();
    let stored = storage.and_then(|storage| storage.get_item(STORAGE_KEY).ok().flatten());
    let stored = stored.unwrap_or_default();
    Palette::from_stored(&stored)
}

fn store_palette(palette: Palette) {
    let storage = window().local_storage().ok().flatten();
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(STORAGE_KEY, &palette.stored());
}

fn show_palette(palette: Palette) {
    let Some(root) = document().document_element() else {
        return;
    };
    let _ = root.set_attribute(SCOPE_ATTRIBUTE, palette.scope());
}

fn follow_other_tabs(shown: RwSignal<Palette>) {
    let on_storage = move |event: web_sys::Event| {
        let Some(event) = event.dyn_ref::<StorageEvent>() else {
            return;
        };
        let key = event.key();
        let is_palette = key.as_deref() == Some(STORAGE_KEY);
        if is_palette {
            shown.set(stored_palette());
        }
    };
    let _listener = window_event_listener_untyped("storage", on_storage);
}

pub fn provide_palette() {
    let shown = RwSignal::new(stored_palette());
    provide_context(PagePalette { shown });
    Effect::new(move |_| show_palette(shown.get()));
    follow_other_tabs(shown);
}

pub fn use_page_palette() -> PagePalette {
    expect_context::<PagePalette>()
}

#[component]
pub fn PaletteRules() -> impl IntoView {
    let palette = use_page_palette();
    let custom_rules = move || palette.current().custom_rules();
    view! {
        <style>{preset_rules()}</style>
        <style>{custom_rules}</style>
    }
}
