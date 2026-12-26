use leptos::prelude::*;

use super::details::ThemeDetails;
use super::generator_panel::ThemeGeneratorPanel;
use super::model::css::stylesheet_of;
use super::model::generator::{DEFAULT_CHOICE, GeneratorChoice, generate_theme};
use super::model::palette::Palette;
use super::model::presets::{Preset, default_preset};
use super::model::share::{GENERATOR_ANCHOR, choice_from_search, share_url_of};
use super::preset_gallery::PresetGallery;
use super::preview::ThemePreview;
use crate::site::palette::use_page_palette;

const SECTION_TITLE: &str = "text-base font-semibold";

const SECTION_LEAD: &str = "text-muted-foreground text-[13px]";

const CUSTOM_NAME: &str = "custom theme";

#[component]
pub fn ThemesWorkbench() -> impl IntoView {
    let location = window().location();
    let search = location.search().unwrap_or_default();
    let origin = location.origin().unwrap_or_default();
    let address_choice = choice_from_search(&search);
    let palette = use_page_palette();
    if let Some(choice) = address_choice {
        palette.choose(Palette::Custom(choice));
    }

    let last_choice = RwSignal::new(DEFAULT_CHOICE);
    let choice = Memo::new(move |_| {
        let custom_choice = palette.current().choice();
        custom_choice.unwrap_or_else(|| last_choice.get())
    });
    let picked = Memo::new(move |_| {
        let preset = palette.current().preset();
        preset.unwrap_or_else(default_preset)
    });
    let generated = Memo::new(move |_| generate_theme(choice.get()));
    let custom_stylesheet = Memo::new(move |_| {
        let choice = choice.get();
        generated.with(|theme| stylesheet_of(theme, choice))
    });
    let share_url = Signal::derive(move || share_url_of(&origin, choice.get()));

    let scope = Memo::new(move |_| palette.current().scope());
    let preview_name = Memo::new(move |_| {
        let preset = palette.current().preset();
        preset.map_or(CUSTOM_NAME, |preset| preset.item_name)
    });
    let picked_swatch = Signal::derive(move || {
        let preset = palette.current().preset();
        let name = preset.map_or("", |preset| preset.name);
        name.to_string()
    });

    let pick_preset = move |preset: &'static Preset| {
        palette.choose(Palette::Preset(preset));
    };
    let change_choice = move |next: GeneratorChoice| {
        last_choice.set(next);
        palette.choose(Palette::Custom(next));
    };

    view! {
        <div class="grid grid-cols-1 gap-x-12 gap-y-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] lg:items-start">
            <section
                aria-labelledby="themes-gallery-title"
                class="flex flex-col gap-5 lg:col-start-1 lg:row-start-1"
            >
                <div class="flex flex-col gap-1">
                    <h2 id="themes-gallery-title" class=SECTION_TITLE>
                        "Pick a theme"
                    </h2>
                    <p class=SECTION_LEAD>
                        "The whole site takes its colours. Each one installs with a single command and changes colour only."
                    </p>
                </div>
                <PresetGallery picked_name=picked_swatch on_pick=pick_preset />
            </section>
            <ThemePreview
                scope
                name=preview_name
                class="lg:sticky lg:top-20 lg:col-start-2 lg:row-span-3 lg:row-start-1 lg:max-h-[calc(100dvh-6rem)] lg:overflow-y-auto"
            />
            <div class="lg:col-start-1 lg:row-start-2">
                <ThemeDetails preset=picked />
            </div>
            <section
                id=GENERATOR_ANCHOR
                aria-labelledby="themes-generator-title"
                class="flex scroll-mt-20 flex-col gap-5 lg:col-start-1 lg:row-start-3"
            >
                <div class="flex flex-col gap-1">
                    <h2 id="themes-generator-title" class=SECTION_TITLE>
                        "Make your own"
                    </h2>
                    <p class=SECTION_LEAD>
                        "Choose a hue, a neutral family and a radius. A lightness moves only as far as a pair needs to stay readable, and the result is a stylesheet to paste or a link to share."
                    </p>
                </div>
                <ThemeGeneratorPanel
                    choice
                    theme=generated
                    stylesheet=custom_stylesheet
                    share_url
                    on_change=change_choice
                />
            </section>
        </div>
    }
}
