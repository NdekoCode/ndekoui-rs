use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CodeIcon;

use super::content::ClientMark;
use crate::components::lib::brand_logos::BrandLogo;

const NEUTRAL_TILE: &str = "#27272a";

const APP_TILE: &str = "flex size-10 items-center justify-center rounded-[0.7rem] bg-[linear-gradient(to_bottom,color-mix(in_oklab,var(--tile)_80%,white),var(--tile))] text-white shadow-[inset_0_1px_0_rgb(255_255_255/0.22),inset_0_0_0_1px_rgb(255_255_255/0.08),0_1px_2px_rgb(0_0_0/0.3)] [&_svg]:size-5 [&_svg]:text-white!";

pub fn client_mark_of(mark: ClientMark) -> Element {
    match mark {
        ClientMark::Brand(brand) => rsx! {
            BrandLogo { brand }
        },
        ClientMark::Path {
            path,
            view_box,
            class,
        } => {
            let classes = cn(&["size-4 shrink-0 fill-current", class]);
            rsx! {
                svg { "viewBox": view_box, "aria-hidden": "true", class: classes,
                    path { "fill-rule": "evenodd", "clip-rule": "evenodd", "d": path }
                }
            }
        }
        ClientMark::Neutral => rsx! {
            CodeIcon {}
        },
    }
}

pub fn tile_colour_of(mark: ClientMark) -> &'static str {
    match mark {
        ClientMark::Brand(brand) => brand.brand().hex,
        ClientMark::Path { .. } | ClientMark::Neutral => NEUTRAL_TILE,
    }
}

pub fn app_tile_of(mark: ClientMark) -> Element {
    let tile_colour = tile_colour_of(mark);
    rsx! {
        span { style: "--tile:{tile_colour}", class: APP_TILE, {client_mark_of(mark)} }
    }
}
