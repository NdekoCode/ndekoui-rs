use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
    #[props(into)] initial: String,
    series: Option<SeriesSlot>,
    #[props(default)] size: LetterTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let style = plate_style_of(series);
    let material = material_of(series);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LETTER_TILE, material, size.class(), &caller_classes]);

    rsx! {
        span { "aria-hidden": "true", style, class: classes, "{initial}" }
    }
}
