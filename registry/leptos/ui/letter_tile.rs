use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

const LETTER_TILE: &str =
    "inline-flex shrink-0 items-center justify-center leading-none font-semibold select-none";

/// The size of a letter tile, from the height of a line of small text to a
/// list's leading picture.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl LetterTileSize {
    /// The classes of the size: its square, its corners and its letter.
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px] text-[9px]",
            Self::Md => "size-5 rounded-[5px] text-[10px]",
            Self::Lg => "size-7 rounded-md text-xs",
        }
    }
}

/// The material of the tile: a neutral key cap, or a gem plate in the
/// series colour.
fn material_of(series: Option<SeriesSlot>) -> &'static str {
    if series.is_none() {
        return "keycap-3d text-foreground";
    }
    "gem-plate"
}

/// The value of the tile's `style`: the series colour as `--gem`, or none
/// for a neutral tile.
fn plate_style_of(series: Option<SeriesSlot>) -> Option<String> {
    let slot = series?;
    let color = series_color_of(slot);
    let style = format!("--gem:{color}");
    Some(style)
}

/// A letter on a tile for what a letter names: a lettered choice, a product
/// whose mark cannot be shown. A person, an agent or a company wears a
/// picture instead.
#[component]
pub fn LetterTile(
    #[prop(into)] initial: Signal<String>,
    /// Without a series the tile stays neutral, for views where agents
    /// already own the series colours.
    #[prop(into, optional)]
    series: MaybeProp<SeriesSlot>,
    #[prop(into, optional)] size: Signal<LetterTileSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let style = move || {
        let chosen_series = series.get();
        plate_style_of(chosen_series)
    };
    let classes = move || {
        let chosen_series = series.get();
        let material = material_of(chosen_series);
        let chosen_size = size.get();
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LETTER_TILE, material, chosen_size.class(), &caller_classes])
    };
    let letter = move || initial.get();

    view! {
        <span aria-hidden="true" style=style class=classes>
            {letter}
        </span>
    }
}
