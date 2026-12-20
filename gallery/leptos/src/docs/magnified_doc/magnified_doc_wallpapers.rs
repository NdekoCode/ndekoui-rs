//! The wallpapers of ndekoui's Magnified doc page, as
//! `app/docs/magnified-doc/magnified-doc-wallpapers.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::image_tabs::ImageTabsTransition;
use crate::components::core::magnified_doc::{
    MagnifiedDoc, MagnifiedDocDock, MagnifiedDocImage, MagnifiedDocItem, MagnifiedDocStage,
};

struct Wallpaper {
    value: &'static str,
    label: &'static str,
    src: &'static str,
}

const WALLPAPERS: [Wallpaper; 6] = [
    Wallpaper {
        value: "bay",
        label: "Bay",
        src: "/images/scenes/scene-01.svg",
    },
    Wallpaper {
        value: "meadow",
        label: "Meadow",
        src: "/images/scenes/scene-02.svg",
    },
    Wallpaper {
        value: "ridge",
        label: "Ridge",
        src: "/images/scenes/scene-03.svg",
    },
    Wallpaper {
        value: "valley",
        label: "Valley",
        src: "/images/scenes/scene-04.svg",
    },
    Wallpaper {
        value: "dunes",
        label: "Dunes",
        src: "/images/scenes/scene-06.svg",
    },
    Wallpaper {
        value: "night",
        label: "Night",
        src: "/images/scenes/scene-07.svg",
    },
];

fn picture_view(wallpaper: &'static Wallpaper) -> impl IntoView {
    let label = wallpaper.label;

    view! {
        <MagnifiedDocImage
            value=wallpaper.value
            src=wallpaper.src
            alt=format!("{label} wallpaper")
        />
    }
}

fn item_view(wallpaper: &'static Wallpaper) -> impl IntoView {
    view! {
        <MagnifiedDocItem value=wallpaper.value label=wallpaper.label>
            <img src=wallpaper.src alt="" draggable="false" class="size-full object-cover" />
        </MagnifiedDocItem>
    }
}

#[component]
pub fn MagnifiedDocWallpapers() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl px-4 py-8">
            <MagnifiedDoc default_value="valley">
                <MagnifiedDocStage transition=ImageTabsTransition::Clip>
                    {WALLPAPERS.iter().map(picture_view).collect_view()}
                </MagnifiedDocStage>
                <MagnifiedDocDock aria_label="Wallpapers" magnification=1.7>
                    {WALLPAPERS.iter().map(item_view).collect_view()}
                </MagnifiedDocDock>
            </MagnifiedDoc>
        </div>
    }
}
