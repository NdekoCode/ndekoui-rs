use ndekoui_gpui::prelude::*;

use crate::components::core::image_tabs::ImageTabsTransition;
use crate::components::core::magnified_doc::{
    MagnifiedDoc, MagnifiedDocDock, MagnifiedDocImage, MagnifiedDocItem, MagnifiedDocStage,
};

#[derive(Clone)]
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

pub struct MagnifiedDocWallpapers {
    key: Key,
}

component!(MagnifiedDocWallpapers);
ndekoui_gpui::default_new!(MagnifiedDocWallpapers);

#[allow(dead_code)]
impl MagnifiedDocWallpapers {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagnifiedDocWallpapers {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(42.0)).px_4().py_8())
            .child(
                MagnifiedDoc::new()
                    .default_value("valley")
                    .child(
                        MagnifiedDocStage::new()
                            .transition(ImageTabsTransition::Clip)
                            .children(WALLPAPERS.iter().map(|wallpaper| {
                                MagnifiedDocImage::new()
                                    .key(wallpaper.value)
                                    .value(wallpaper.value)
                                    .src(wallpaper.src)
                                    .alt(format!("{} wallpaper", wallpaper.label))
                            })),
                    )
                    .child(
                        MagnifiedDocDock::new()
                            .aria_label("Wallpapers")
                            .magnification(1.7)
                            .children(WALLPAPERS.iter().map(|wallpaper| {
                                MagnifiedDocItem::new()
                                    .key(wallpaper.value)
                                    .value(wallpaper.value)
                                    .label(wallpaper.label)
                                    .child(
                                        img(wallpaper.src)
                                            .look(
                                                Look::new()
                                                    .size_full()
                                                    .object_fit(ObjectFit::Cover),
                                            )
                                            .aria_label(""),
                                    )
                            })),
                    ),
            )
    }
}
