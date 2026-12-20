//! The presets, the preview and the generator, as `themes-workbench.tsx`
//! lays them out. They share one preview: it follows whichever of the two
//! was touched last.

use dioxus::prelude::*;

use super::details::ThemeDetails;
use super::generator_panel::ThemeGeneratorPanel;
use super::model::css::{CUSTOM_SCOPE, scoped, stylesheet_of};
use super::model::generator::{DEFAULT_CHOICE, GeneratorChoice, generate_theme};
use super::model::presets::{Preset, default_preset};
use super::model::share::{GENERATOR_ANCHOR, choice_from_search, share_url_of};
use super::preset_gallery::PresetGallery;
use super::preview::ThemePreview;

const SECTION_TITLE: &str = "text-base font-semibold";

const SECTION_LEAD: &str = "text-muted-foreground text-[13px]";

const CUSTOM_NAME: &str = "custom theme";

const READ_ORIGIN: &str = "dioxus.send(window.location.origin);";

/// The query of a route, such as `hue=17` in `/themes?hue=17#generator`.
fn query_of(route: &str) -> &str {
    let without_fragment = route.split('#').next().unwrap_or_default();
    let parts = without_fragment.split_once('?');
    parts.map_or("", |(_, query)| query)
}

/// Where the gallery is served from, once a script has read it.
fn use_origin() -> String {
    let mut origin = use_signal(String::new);
    use_future(move || async move {
        let mut reading = document::eval(READ_ORIGIN);
        let read = reading.recv::<String>().await;
        if let Ok(read) = read {
            origin.set(read);
        }
    });
    origin()
}

#[component]
pub fn ThemesWorkbench() -> Element {
    let address_choice = use_hook(|| {
        let route = history().current_route();
        choice_from_search(query_of(&route))
    });
    let is_shared = address_choice.is_some();
    let first_choice = address_choice.unwrap_or(DEFAULT_CHOICE);
    let origin = use_origin();

    let mut picked = use_signal(default_preset);
    let mut choice = use_signal(|| first_choice);
    let mut shows_custom = use_signal(|| is_shared);
    let generated = use_memo(move || generate_theme(choice()));
    let custom_stylesheet = use_memo(move || stylesheet_of(&generated.read(), choice()));
    let share_url = share_url_of(&origin, choice());
    let custom_rules = scoped(&custom_stylesheet.read(), CUSTOM_SCOPE);

    let preset = picked();
    let mut scope = preset.name;
    let mut preview_name = preset.item_name;
    let mut picked_name = preset.name;
    if shows_custom() {
        scope = CUSTOM_SCOPE;
        preview_name = CUSTOM_NAME;
        // No swatch is picked while the generator draws the preview.
        picked_name = "";
    }

    let pick_preset = move |next: &'static Preset| {
        picked.set(next);
        shows_custom.set(false);
    };
    let change_choice = move |next: GeneratorChoice| {
        choice.set(next);
        shows_custom.set(true);
    };

    rsx! {
        style { "{custom_rules}" }
        div { class: "grid grid-cols-1 gap-x-12 gap-y-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-start",
            section {
                "aria-labelledby": "themes-gallery-title",
                class: "flex flex-col gap-5 lg:col-start-1 lg:row-start-1",
                div { class: "flex flex-col gap-1",
                    h2 { id: "themes-gallery-title", class: SECTION_TITLE, "Pick a theme" }
                    p { class: SECTION_LEAD,
                        "The preview takes its colours. Each one installs with a single command and changes colour only."
                    }
                }
                PresetGallery { picked_name, on_pick: pick_preset }
            }
            ThemePreview {
                scope,
                name: preview_name,
                class: "lg:sticky lg:top-20 lg:col-start-2 lg:row-span-3 lg:row-start-1 lg:max-h-[calc(100dvh-6rem)] lg:overflow-y-auto",
            }
            div { class: "lg:col-start-1 lg:row-start-2",
                ThemeDetails { preset }
            }
            section {
                id: GENERATOR_ANCHOR,
                "aria-labelledby": "themes-generator-title",
                class: "flex scroll-mt-20 flex-col gap-5 lg:col-start-1 lg:row-start-3",
                div { class: "flex flex-col gap-1",
                    h2 { id: "themes-generator-title", class: SECTION_TITLE, "Make your own" }
                    p { class: SECTION_LEAD,
                        "Choose a hue, a neutral family and a radius. A lightness moves only as far as a pair needs to stay readable, and the result is a stylesheet to paste or a link to share."
                    }
                }
                ThemeGeneratorPanel {
                    choice: choice(),
                    theme: generated(),
                    stylesheet: custom_stylesheet(),
                    share_url,
                    on_change: change_choice,
                }
            }
        }
    }
}
