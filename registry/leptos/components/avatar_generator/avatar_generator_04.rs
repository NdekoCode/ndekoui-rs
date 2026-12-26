use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, PALETTES,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::art_option::CARD;

const SEED: &str = "Tidal Paper Co";

const PALETTE_ROW: &str = "focus-visible:ring-ring/30 flex w-full cursor-pointer items-center gap-3 rounded-md px-2.5 py-2 text-left text-[13px] outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] aria-pressed:bg-foreground/[0.06]";

const STYLES: [ArtStyle; 4] = [
    ArtStyle::Tiles,
    ArtStyle::Rings,
    ArtStyle::Pixel,
    ArtStyle::Critter,
];

fn art_of(style: ArtStyle, palette: Option<usize>, shape: ArtShape) -> ArtOptions {
    let options = ArtOptions::new(SEED, style).with_shape(shape);
    ArtOptions { palette, ..options }
}

fn shape_named(id: &str) -> ArtShape {
    match id {
        "rounded" => ArtShape::Rounded,
        "square" => ArtShape::Square,
        _ => ArtShape::Circle,
    }
}

fn shape_segments() -> Vec<Segment> {
    vec![
        Segment::new("circle", "Circle"),
        Segment::new("rounded", "Rounded"),
        Segment::new("square", "Square"),
    ]
}

fn dot_style_of(color: &str) -> String {
    format!("background:{color}")
}

fn colors_of(palette: &ArtPalette) -> Vec<&'static str> {
    let mut colors = vec![palette.ground];
    colors.extend(palette.colors);
    colors
}

fn drawn_name() -> &'static str {
    let options = ArtOptions::new(SEED, ArtStyle::Tiles);
    PALETTES[options.palette_index()].name
}

#[component]
fn PaletteRow(
    name: &'static str,
    #[prop(into, optional)] hint: Option<String>,
    colors: Vec<&'static str>,
    #[prop(into)] is_chosen: Signal<bool>,
    #[prop(into)] on_pick: Callback<()>,
) -> impl IntoView {
    let hint = hint.map(|hint| {
        view! { <span class="text-muted-foreground text-xs">{hint}</span> }
    });
    let dots = colors.into_iter().map(|color| {
        view! {
            <span class="ring-card size-4 rounded-full ring-2" style=dot_style_of(color)></span>
        }
    });
    view! {
        <button
            type="button"
            aria-pressed=move || is_chosen.get().to_string()
            class=PALETTE_ROW
            on:click=move |_| on_pick.run(())
        >
            <span class="min-w-0 flex-1 truncate">{name}</span>
            {hint}
            <span class="flex -space-x-1">{dots.collect_view()}</span>
            <span class="text-primary-ink flex size-3.5 [&_svg]:size-3.5">
                <Show when=move || is_chosen.get()>
                    <CheckIcon />
                </Show>
            </span>
        </button>
    }
}

#[component]
pub fn AvatarGenerator04() -> impl IntoView {
    let palette = RwSignal::new(Some(1_usize));
    let shape_id = RwSignal::new("rounded".to_string());
    let shape = Memo::new(move |_| shape_id.with(|id| shape_named(id)));
    let art_in =
        move |style: ArtStyle| Signal::derive(move || art_of(style, palette.get(), shape.get()));
    let style_view = move |style: ArtStyle| {
        let label = format!("{} style", style.label());
        view! { <AvatarArt options=art_in(style) label=label class="size-20" /> }
    };
    let palette_view = move |(index, choice): (usize, &'static ArtPalette)| {
        let is_chosen = Signal::derive(move || palette.get() == Some(index));
        view! {
            <PaletteRow
                name=choice.name
                colors=colors_of(choice)
                is_chosen=is_chosen
                on_pick=move |_: ()| palette.set(Some(index))
            />
        }
    };
    let palettes = PALETTES.iter().enumerate().map(palette_view).collect_view();
    let is_drawn = Signal::derive(move || palette.get().is_none());
    view! {
        <section
            aria-label="Avatar palette"
            class=cn(&[CARD, "grid w-full max-w-2xl gap-1.5 p-1.5 sm:grid-cols-2"])
        >
            <div class="bg-foreground/[0.03] flex flex-col justify-between gap-6 rounded-lg p-5">
                <div class="grid grid-cols-2 justify-items-center gap-5">
                    {STYLES.into_iter().map(style_view).collect_view()}
                </div>
                <div class="bg-card hairline-ring ring-border flex items-center gap-2.5 rounded-lg p-2.5">
                    <AvatarArt options=art_in(ArtStyle::Tiles) class="size-8" />
                    <div class="flex min-w-0 flex-col">
                        <span class="truncate text-[13px] font-medium">{SEED}</span>
                        <span class="text-muted-foreground truncate text-xs">
                            "Fictional workspace, 12 members"
                        </span>
                    </div>
                </div>
            </div>
            <div class="flex flex-col gap-3 p-2">
                <Segments
                    label="Shape"
                    value=shape_id
                    segments=shape_segments()
                    on_value_change=move |id: String| shape_id.set(id)
                />
                <div role="group" aria-label="Palette" class="flex flex-col gap-0.5">
                    <PaletteRow
                        name="From the name"
                        hint=drawn_name()
                        colors=Vec::new()
                        is_chosen=is_drawn
                        on_pick=move |_: ()| palette.set(None)
                    />
                    {palettes}
                </div>
            </div>
        </section>
    }
}
