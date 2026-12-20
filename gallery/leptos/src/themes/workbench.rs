//! The presets, the preview and the generator, as `themes-workbench.tsx`
//! lays them out. They share one preview: it follows whichever of the two
//! was touched last.

use leptos::prelude::*;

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

#[component]
pub fn ThemesWorkbench() -> impl IntoView {
    let location = window().location();
    let search = location.search().unwrap_or_default();
    let origin = location.origin().unwrap_or_default();
    let address_choice = choice_from_search(&search);
    let is_shared = address_choice.is_some();
    let first_choice = address_choice.unwrap_or(DEFAULT_CHOICE);

    let picked = RwSignal::new(default_preset());
    let choice = RwSignal::new(first_choice);
    let shows_custom = RwSignal::new(is_shared);
    let generated = Memo::new(move |_| generate_theme(choice.get()));
    let custom_stylesheet = Memo::new(move |_| {
        let choice = choice.get();
        generated.with(|theme| stylesheet_of(theme, choice))
    });
    let share_url = Signal::derive(move || share_url_of(&origin, choice.get()));
    let custom_rules = move || custom_stylesheet.with(|css| scoped(css, CUSTOM_SCOPE));

    let scope = Memo::new(move |_| {
        if shows_custom.get() {
            return CUSTOM_SCOPE;
        }
        picked.get().name
    });
    let preview_name = Memo::new(move |_| {
        if shows_custom.get() {
            return CUSTOM_NAME;
        }
        picked.get().item_name
    });
    // No swatch is picked while the generator draws the preview.
    let picked_swatch = Signal::derive(move || {
        if shows_custom.get() {
            return String::new();
        }
        picked.get().name.to_string()
    });

    let pick_preset = move |preset: &'static Preset| {
        picked.set(preset);
        shows_custom.set(false);
    };
    let change_choice = move |next: GeneratorChoice| {
        choice.set(next);
        shows_custom.set(true);
    };

    view! {
        <style>{custom_rules}</style>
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
                        "The preview takes its colours. Each one installs with a single command and changes colour only."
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
