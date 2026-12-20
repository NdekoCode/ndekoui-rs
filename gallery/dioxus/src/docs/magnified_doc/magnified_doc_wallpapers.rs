//! The wallpapers of ndekoui's Magnified doc page, as
//! `app/docs/magnified-doc/magnified-doc-wallpapers.tsx` draws it.

use dioxus::prelude::*;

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

#[component]
pub fn MagnifiedDocWallpapers() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl px-4 py-8",
            MagnifiedDoc { default_value: "valley",
                MagnifiedDocStage { transition: ImageTabsTransition::Clip,
                    for wallpaper in &WALLPAPERS {
                        MagnifiedDocImage {
                            key: "{wallpaper.value}",
                            value: wallpaper.value,
                            src: wallpaper.src,
                            alt: "{wallpaper.label} wallpaper",
                        }
                    }
                }
                MagnifiedDocDock { aria_label: "Wallpapers", magnification: 1.7,
                    for wallpaper in &WALLPAPERS {
                        MagnifiedDocItem {
                            key: "{wallpaper.value}",
                            value: wallpaper.value,
                            label: wallpaper.label,
                            img {
                                src: wallpaper.src,
                                alt: "",
                                draggable: "false",
                                class: "size-full object-cover",
                            }
                        }
                    }
                }
            }
        }
    }
}
