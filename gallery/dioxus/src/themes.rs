//! The colour themes, as `app/themes/page.tsx` lays them out: the presets to
//! pick, a preview that wears them, their contrasts and stylesheet, and a
//! generator that writes a theme from a hue.

mod contrast_table;
mod css_lines;
mod details;
mod generator_panel;
mod hue_slider;
mod miniature;
#[path = "../../shared/themes/mod.rs"]
pub mod model;
mod preset_gallery;
mod preview;
mod preview_chart;
mod preview_parts;
mod workbench;

use dioxus::prelude::*;

use self::model::css::scoped;
use self::model::presets::{PRESETS, Preset};
use self::workbench::ThemesWorkbench;
use crate::kit::page::{count_label_of, fragment_of, scroll_to_named_target};

const PAGE_TITLE: &str = "Themes for Dioxus and Tailwind CSS - ndekoui";

/// The code surface scrolls inside a fixed height, so a long stylesheet
/// never pushes the page far down.
const SHORT_CODE: &str = "[&_.overflow-auto]:max-h-80";

fn scope_rules_of(preset: &Preset) -> String {
    scoped(preset.stylesheet(), preset.name)
}

#[component]
pub fn ThemesPage() -> Element {
    let count = count_label_of(PRESETS.len(), "theme", "themes");
    let scope_rules = use_hook(|| PRESETS.iter().map(scope_rules_of).collect::<String>());
    let route = history().current_route();
    let named_target = fragment_of(&route);
    let named_target = named_target.map(String::from);
    use_effect(move || {
        let Some(id) = named_target.clone() else {
            return;
        };
        spawn(scroll_to_named_target(id));
    });
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "flex flex-col gap-14",
            style { "{scope_rules}" }
            header { class: "flex flex-col gap-1",
                p { class: "text-primary-ink text-xs font-medium", "{count}" }
                h1 { class: "text-2xl font-semibold text-balance sm:text-3xl", "Themes" }
                p { class: "text-muted-foreground max-w-xl text-[13px] text-balance",
                    "Recolour every ndekoui piece at once. A theme sets the primary colour, brand text, the focus ring and the chart colours for light and dark, and this page measures each pair against WCAG AA."
                }
            }
            ThemesWorkbench {}
        }
    }
}
