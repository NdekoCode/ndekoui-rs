use dioxus::prelude::*;

use super::details::ThemeDetails;
use super::generator_panel::ThemeGeneratorPanel;
use super::model::generator::{DEFAULT_CHOICE, GeneratorChoice, generate_theme};
use super::model::palette::Palette;
use super::model::presets::{Preset, default_preset};
use super::model::share::{GENERATOR_ANCHOR, choice_from_search, share_url_of};
use super::model::written::custom_code_of;
use super::preset_gallery::PresetGallery;
use super::preview::ThemePreview;
use crate::site::framework_switch::use_chosen_framework;
use crate::site::page_heading::GroupHeading;
use crate::site::palette::use_page_palette;
use crate::site::query_of;

const CUSTOM_NAME: &str = "custom theme";

const READ_ORIGIN: &str = "dioxus.send(window.location.origin);";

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
    let page_palette = use_page_palette();
    use_hook(|| {
        if let Some(choice) = address_choice {
            page_palette.choose(Palette::Custom(choice));
        }
    });
    let origin = use_origin();

    let palette = page_palette.current();
    let mut last_choice = use_signal(|| DEFAULT_CHOICE);
    let choice = use_memo(move || {
        let custom_choice = page_palette.current().choice();
        custom_choice.unwrap_or_else(&*last_choice)
    });
    let generated = use_memo(move || generate_theme(choice()));
    let framework = use_chosen_framework();
    let custom_code = use_memo(move || {
        let theme = generated.read();
        custom_code_of(&theme, choice(), framework())
    });
    let share_url = share_url_of(&origin, choice());

    let scope = palette.scope();
    let picked = palette.preset();
    let preset = picked.unwrap_or_else(default_preset);
    let preview_name = picked.map_or(CUSTOM_NAME, |preset| preset.item_name);
    let picked_name = picked.map_or("", |preset| preset.name);

    let pick_preset = move |next: &'static Preset| {
        page_palette.choose(Palette::Preset(next));
    };
    let change_choice = move |next: GeneratorChoice| {
        last_choice.set(next);
        page_palette.choose(Palette::Custom(next));
    };

    rsx! {
        div { class: "grid grid-cols-1 gap-x-6 gap-y-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-start",
            section {
                "aria-labelledby": "themes-gallery-title",
                class: "flex flex-col gap-5 lg:col-start-1 lg:row-start-1",
                GroupHeading {
                    id: "themes-gallery-title",
                    title: "Pick a theme",
                    description: "The whole site takes its colours. Each one installs with a single command and changes colour only.",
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
                GroupHeading {
                    id: "themes-generator-title",
                    title: "Make your own",
                    description: "Choose a hue, a neutral family and a radius. A lightness moves only as far as a pair needs to stay readable, and the result is code to paste or a link to share.",
                }
                ThemeGeneratorPanel {
                    choice: choice(),
                    theme: generated(),
                    code: custom_code(),
                    share_url,
                    on_change: change_choice,
                }
            }
        }
    }
}
