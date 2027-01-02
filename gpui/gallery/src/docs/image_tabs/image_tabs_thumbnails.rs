use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsListVariant, ImageTabsTab,
    ImageTabsTransition,
};

#[derive(Clone)]
struct Photo {
    value: &'static str,
    label: &'static str,
    src: &'static str,
}

const PHOTOS: [Photo; 6] = [
    Photo {
        value: "harbour",
        label: "Harbour at noon",
        src: "/images/scenes/scene-01.svg",
    },
    Photo {
        value: "meadow",
        label: "Meadow road",
        src: "/images/scenes/scene-02.svg",
    },
    Photo {
        value: "ridge",
        label: "North ridge",
        src: "/images/scenes/scene-03.svg",
    },
    Photo {
        value: "valley",
        label: "Low valley",
        src: "/images/scenes/scene-04.svg",
    },
    Photo {
        value: "dunes",
        label: "Dunes at dusk",
        src: "/images/scenes/scene-06.svg",
    },
    Photo {
        value: "night",
        label: "Night camp",
        src: "/images/scenes/scene-07.svg",
    },
];

pub struct ImageTabsThumbnails {
    key: Key,
}

component!(ImageTabsThumbnails);
ndekoui_gpui::default_new!(ImageTabsThumbnails);

#[allow(dead_code)]
impl ImageTabsThumbnails {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageTabsThumbnails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(36.0)).px_4().py_8())
            .child(
                ImageTabs::new()
                    .look(Look::new().gap_3())
                    .default_value("harbour")
                    .orientation(Orientation::Horizontal)
                    .child(
                        ImageTabsFrame::new()
                            .transition(ImageTabsTransition::Clip)
                            .children(PHOTOS.into_iter().map(|photo| {
                                ImageTabsImage::new()
                                    .key(photo.value)
                                    .value(photo.value)
                                    .src(photo.src)
                                    .alt(photo.label)
                            })),
                    )
                    .child(
                        ImageTabsList::new()
                            .variant(ImageTabsListVariant::Thumbnails)
                            .aria_label("Photos")
                            .children(PHOTOS.into_iter().map(|photo| {
                                ImageTabsTab::new()
                                    .key(photo.value)
                                    .value(photo.value)
                                    .aria_label(photo.label)
                                    .child(
                                        img(photo.src)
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
