use ndekoui_gpui::prelude::*;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsDescription, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsTab,
    ImageTabsTitle, ImageTabsTransition,
};

#[derive(Clone)]
struct Season {
    value: &'static str,
    title: &'static str,
    meta: &'static str,
    src: &'static str,
    alt: &'static str,
}

const SEASONS: [Season; 4] = [
    Season {
        value: "spring",
        title: "Spring",
        meta: "March to May, 14 trails open",
        src: "/images/scenes/scene-02.svg",
        alt: "Green hills in spring light",
    },
    Season {
        value: "summer",
        title: "Summer",
        meta: "June to August, all 22 trails open",
        src: "/images/scenes/scene-01.svg",
        alt: "The bay in daylight",
    },
    Season {
        value: "autumn",
        title: "Autumn",
        meta: "September to November, 18 trails open",
        src: "/images/scenes/scene-06.svg",
        alt: "Warm hills in autumn",
    },
    Season {
        value: "night",
        title: "Night walks",
        meta: "Guided, every full moon",
        src: "/images/scenes/scene-07.svg",
        alt: "The valley under a full moon",
    },
];

pub struct ImageTabsSeasons {
    key: Key,
}

component!(ImageTabsSeasons);
ndekoui_gpui::default_new!(ImageTabsSeasons);

#[allow(dead_code)]
impl ImageTabsSeasons {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageTabsSeasons {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(
                ImageTabs::new()
                    .look(
                        Look::new()
                            .items_center()
                            .gap_6()
                            .md(|look| look.grid_columns(&[Track::Fr(3.0), Track::Fr(2.0)])),
                    )
                    .default_value("summer")
                    .child(
                        ImageTabsFrame::new()
                            .look(Look::new().aspect_ratio(4.0 / 3.0))
                            .transition(ImageTabsTransition::Clip)
                            .children(SEASONS.into_iter().map(|season| {
                                ImageTabsImage::new()
                                    .key(season.value)
                                    .value(season.value)
                                    .src(season.src)
                                    .alt(season.alt)
                            })),
                    )
                    .child(ImageTabsList::new().aria_label("Seasons").children(
                        SEASONS.into_iter().map(|season| {
                            ImageTabsTab::new()
                                .key(season.value)
                                .value(season.value)
                                .child(ImageTabsTitle::new().child(season.title))
                                .child(
                                    ImageTabsDescription::new()
                                        .look(Look::new().tabular())
                                        .child(season.meta),
                                )
                        }),
                    )),
            )
    }
}
