use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

const BRAND_TILE: &str = "keycap-3d inline-flex shrink-0 items-center justify-center";

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrandTileSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Xxl,
}

impl BrandTileSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-4 rounded-[4px]",
            Self::Md => "size-5 rounded-[5px]",
            Self::Lg => "size-7 rounded-md",
            Self::Xl => "size-8 rounded-lg",
            Self::Xxl => "size-10 rounded-[10px]",
        }
    }

    pub fn mark_class(self) -> &'static str {
        match self {
            Self::Sm => "size-2.5",
            Self::Md => "size-3",
            Self::Lg => "size-4",
            Self::Xl => "size-4",
            Self::Xxl => "size-5",
        }
    }
}

#[component]
pub fn BrandTile(
    brand: BrandSlug,
    #[props(default)] size: BrandTileSize,
    #[props(into)] title: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BRAND_TILE, size.class(), &caller_classes]);

    rsx! {
        span { class: classes,
            BrandLogo { brand, title, class: size.mark_class() }
        }
    }
}
