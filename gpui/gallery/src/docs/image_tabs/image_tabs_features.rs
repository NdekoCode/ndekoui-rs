use ndekoui_gpui::prelude::*;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsDescription, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsTab,
    ImageTabsTitle,
};

#[derive(Clone)]
struct Feature {
    value: &'static str,
    title: &'static str,
    description: &'static str,
    src: &'static str,
    alt: &'static str,
}

const FEATURES: [Feature; 4] = [
    Feature {
        value: "route",
        title: "Plan the route",
        description: "Drop the stops on a map and the days arrange themselves around the drive.",
        src: "/images/scenes/scene-02.svg",
        alt: "Rolling hills under a pale sky",
    },
    Feature {
        value: "stays",
        title: "Hold the cabins",
        description: "Rooms along the way stay held for 24 hours while the group decides.",
        src: "/images/scenes/scene-04.svg",
        alt: "A valley with a sun low over the ridges",
    },
    Feature {
        value: "evenings",
        title: "Know the evenings",
        description: "Sunset times and the last ferry for every stop, so nobody gets stranded.",
        src: "/images/scenes/scene-07.svg",
        alt: "Hills at night under a large moon",
    },
    Feature {
        value: "album",
        title: "Share one album",
        description: "Photos land in one album per day, sorted by the stop where they were taken.",
        src: "/images/scenes/scene-05.svg",
        alt: "Layered hills in soft evening colours",
    },
];

pub struct ImageTabsFeatures {
    key: Key,
}

component!(ImageTabsFeatures);
ndekoui_gpui::default_new!(ImageTabsFeatures);

#[allow(dead_code)]
impl ImageTabsFeatures {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageTabsFeatures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(
                ImageTabs::new()
                    .look(
                        Look::new()
                            .items_center()
                            .gap_6()
                            .md(|look| look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])),
                    )
                    .default_value("route")
                    .child(
                        ImageTabsList::new()
                            .aria_label("Trip planner features")
                            .children(FEATURES.into_iter().map(|feature| {
                                ImageTabsTab::new()
                                    .key(feature.value)
                                    .value(feature.value)
                                    .child(ImageTabsTitle::new().child(feature.title))
                                    .child(ImageTabsDescription::new().child(feature.description))
                            })),
                    )
                    .child(
                        ImageTabsFrame::new().children(FEATURES.into_iter().map(|feature| {
                            ImageTabsImage::new()
                                .key(feature.value)
                                .value(feature.value)
                                .src(feature.src)
                                .alt(feature.alt)
                        })),
                    ),
            )
    }
}
