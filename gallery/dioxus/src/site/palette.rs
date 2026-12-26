use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::Serialize;

use super::page_events::use_page_events;
use crate::themes::model::palette::Palette;
use crate::themes::model::presets::preset_rules;

const PALETTE_ENGINE: &str = include_str!("palette.js");

#[derive(Serialize)]
struct ShownPalette {
    scope: &'static str,
    stored: String,
}

#[derive(Clone, Copy)]
pub struct PagePalette {
    shown: Signal<Palette>,
    engine: Eval,
}

impl PagePalette {
    pub fn current(self) -> Palette {
        self.shown.cloned()
    }

    pub fn choose(mut self, palette: Palette) {
        self.shown.set(palette);
        let choice = ShownPalette {
            scope: palette.scope(),
            stored: palette.stored(),
        };
        let _ = self.engine.send(choice);
    }
}

pub fn use_palette_provider() {
    let mut shown = use_signal(Palette::default);
    let follow_page = move |stored: String| {
        let palette = Palette::from_stored(&stored);
        shown.set(palette);
    };
    let engine = use_page_events(PALETTE_ENGINE, follow_page);
    use_context_provider(|| PagePalette { shown, engine });
}

pub fn use_page_palette() -> PagePalette {
    use_context::<PagePalette>()
}

#[component]
pub fn PaletteRules() -> Element {
    let palette = use_page_palette();
    let rules = use_hook(preset_rules);
    let custom_rules = palette.current().custom_rules();
    rsx! {
        style { "{rules}" }
        style { "{custom_rules}" }
    }
}
