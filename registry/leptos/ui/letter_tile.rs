use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

const LETTER_TILE: &str =
    "inline-flex shrink-0 items-center justify-center leading-none font-semibold select-none";

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl LetterTileSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px] text-[9px]",
            Self::Md => "size-5 rounded-[5px] text-[10px]",
            Self::Lg => "size-7 rounded-md text-xs",
        }
    }
}

fn material_of(series: Option<SeriesSlot>) -> &'static str {
    if series.is_none() {
        return "keycap-3d text-foreground";
    }
    "gem-plate"
}

fn plate_style_of(series: Option<SeriesSlot>) -> Option<String> {
    let slot = series?;
    let color = series_color_of(slot);
    let style = format!("--gem:{color}");
    Some(style)
}

#[component]
pub fn LetterTile(
    #[prop(into)] initial: Signal<String>,
    #[prop(into, optional)] series: MaybeProp<SeriesSlot>,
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
