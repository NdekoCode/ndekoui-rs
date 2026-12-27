use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::model::{COUNTS, Picture, Studio};
use super::picture::{PALETTES, RATIOS, STYLES, Style};
use super::picture_view::Drawing;

const CHOICE: &str = "focus-visible:ring-ring/25 cursor-pointer rounded-lg p-1 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GROUP_TITLE: &str = "text-[13px] font-medium";

const SAMPLE_SEED: u32 = 58;

fn choice_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10 text-primary-ink";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn ratio_segments() -> Vec<Segment> {
    let ratios = RATIOS.into_iter();
    let segments = ratios.map(|ratio| Segment::new(ratio.id(), ratio.id()));
    segments.collect()
}

fn count_segments() -> Vec<Segment> {
    let counts = COUNTS.into_iter();
    let segments = counts.map(|count| Segment::new(count.to_string(), count.to_string()));
    segments.collect()
}

fn sample_of(studio: &Studio, style: Style) -> Picture {
    let mut recipe = studio.recipe;
    recipe.style = style;
    recipe.ratio = RATIOS[1];
    Picture {
        id: 0,
        seed: SAMPLE_SEED,
        prompt: String::new(),
        recipe,
        progress: 100,
        is_saved: false,
    }
}

fn swatch_of(color: &str) -> String {
    format!("background-color:{color}")
}

#[component]
fn StyleChoice(style: Style, studio: RwSignal<Studio>) -> impl IntoView {
    let is_chosen = Memo::new(move |_| studio.with(|studio| studio.recipe.style == style));
    let sample = Memo::new(move |_| studio.with(|studio| sample_of(studio, style)));
    let drawing = move || {
        view! { <Drawing picture=sample.get() class="block w-full rounded-md" /> }
    };
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            on:click=move |_| studio.update(|studio| studio.change_style(style.label()))
            class=move || cn(&[CHOICE, choice_look_of(is_chosen.get())])
        >
            {drawing}
            <span class="block px-1 pt-1 text-xs font-medium">{style.label()}</span>
        </button>
    }
}

#[component]
fn StyleChoices(studio: RwSignal<Studio>) -> impl IntoView {
    let choices = STYLES
        .into_iter()
        .map(|style| view! { <StyleChoice style=style studio=studio /> })
        .collect_view();
    view! {
        <div role="group" aria-label="Style" class="grid grid-cols-2 gap-1">
            {choices}
        </div>
    }
}

#[component]
fn PaletteChoice(index: usize, studio: RwSignal<Studio>) -> impl IntoView {
    let (name, colors) = PALETTES[index];
    let is_chosen = Memo::new(move |_| studio.with(|studio| studio.recipe.palette == index));
    let swatches = colors
        .into_iter()
        .map(|color| view! { <span class="h-4 w-2" style=swatch_of(color)></span> })
        .collect_view();
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            on:click=move |_| studio.update(|studio| studio.change_palette(index))
            class=move || {
                cn(&[
                    CHOICE,
                    choice_look_of(is_chosen.get()),
                    "flex items-center gap-2 px-2 py-1.5",
                ])
            }
        >
            <span aria-hidden="true" class="flex overflow-hidden rounded-full">
                {swatches}
            </span>
            <span class="truncate text-xs font-medium">{name}</span>
        </button>
    }
}

#[component]
fn PaletteChoices(studio: RwSignal<Studio>) -> impl IntoView {
    let places = 0..PALETTES.len();
    let choices = places
        .map(|index| view! { <PaletteChoice index=index studio=studio /> })
        .collect_view();
    view! {
        <div role="group" aria-label="Palette" class="grid grid-cols-2 gap-1">
            {choices}
        </div>
    }
}

#[component]
pub fn SettingsPanel(studio: RwSignal<Studio>) -> impl IntoView {
    let ratio = Signal::derive(move || studio.with(|studio| studio.recipe.ratio.id().to_string()));
    let detail = Memo::new(move |_| studio.with(|studio| studio.recipe.detail));
    let detail_values = Signal::derive(move || vec![f64::from(detail.get())]);
    let count = Signal::derive(move || studio.with(|studio| studio.count.to_string()));
    let ratios = Signal::derive(ratio_segments);
    let counts = Signal::derive(count_segments);
    let change_ratio = Callback::new(move |id: String| {
        studio.update(|studio| studio.change_ratio(&id));
    });
    let change_count = Callback::new(move |id: String| {
        studio.update(|studio| studio.change_count(&id));
    });
    let change_detail = Callback::new(move |values: Vec<f64>| {
        if let Some(value) = values.first() {
            studio.update(|studio| studio.change_detail(*value));
        }
    });
    view! {
        <div class="flex flex-col gap-6 p-4">
            <section class="flex flex-col gap-2">
                <h2 class=GROUP_TITLE>"Style"</h2>
                <StyleChoices studio=studio />
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=GROUP_TITLE>"Palette"</h2>
                <PaletteChoices studio=studio />
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=GROUP_TITLE>"Shape"</h2>
                <Segments
                    label="Shape"
                    value=ratio
                    segments=ratios
                    on_value_change=change_ratio
                    class="w-full"
                    item_class="flex-1"
                />
            </section>
            <section class="flex flex-col gap-3">
                <div class="flex justify-between">
                    <h2 class=GROUP_TITLE>"Detail"</h2>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || detail.get()} " of 9"
                    </span>
                </div>
                <Slider
                    value=detail_values
                    min=1.0
                    max=9.0
                    step=1.0
                    thumb_labels=vec!["Detail".to_string()]
                    on_value_change=change_detail
                />
            </section>
            <section class="flex flex-col gap-2">
                <h2 class=GROUP_TITLE>"Pictures"</h2>
                <Segments
                    label="Pictures"
                    value=count
                    segments=counts
                    on_value_change=change_count
                    class="w-full"
                    item_class="flex-1"
                />
            </section>
        </div>
    }
}
