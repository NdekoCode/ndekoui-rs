use ndekoui_gpui::prelude::*;

use crate::components::core::masonry_grid::{MasonryGrid, MasonryGridItem};

#[derive(Clone)]
struct Photo {
    id: &'static str,
    title: &'static str,
    src: &'static str,
    shape: fn() -> Look,
}

const PHOTOS: [Photo; 9] = [
    Photo {
        id: "harbour",
        title: "Harbour at noon",
        src: "/images/scenes/scene-01.svg",
        shape: || Look::new().aspect_ratio(3.0 / 4.0),
    },
    Photo {
        id: "meadow",
        title: "Meadow road",
        src: "/images/scenes/scene-02.svg",
        shape: || Look::new().aspect_ratio(3.0 / 2.0),
    },
    Photo {
        id: "ridge",
        title: "North ridge",
        src: "/images/scenes/scene-03.svg",
        shape: || Look::new().aspect_square(),
    },
    Photo {
        id: "valley",
        title: "Low valley",
        src: "/images/scenes/scene-04.svg",
        shape: || Look::new().aspect_ratio(4.0 / 5.0),
    },
    Photo {
        id: "hills",
        title: "Hills after rain",
        src: "/images/scenes/scene-05.svg",
        shape: || Look::new().aspect_ratio(3.0 / 2.0),
    },
    Photo {
        id: "dunes",
        title: "Dunes at dusk",
        src: "/images/scenes/scene-06.svg",
        shape: || Look::new().aspect_ratio(2.0 / 3.0),
    },
    Photo {
        id: "night",
        title: "Night camp",
        src: "/images/scenes/scene-07.svg",
        shape: || Look::new().aspect_square(),
    },
    Photo {
        id: "shore",
        title: "Morning shore",
        src: "/images/scenes/scene-08.svg",
        shape: || Look::new().aspect_ratio(3.0 / 4.0),
    },
    Photo {
        id: "bay",
        title: "The bay again",
        src: "/images/scenes/scene-01.svg",
        shape: || Look::new().aspect_ratio(3.0 / 2.0),
    },
];

fn photo_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .w_full()
        .rounded(theme().radius_xl)
        .object_fit(ObjectFit::Cover)
}

fn item_of(photo: &Photo) -> MasonryGridItem {
    let image_look = cn([photo_look(), (photo.shape)()]);
    let figure = div()
        .look(Look::new().flex().flex_col().gap_2())
        .child(img(photo.src).look(image_look).aria_label(photo.title))
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(photo.title),
        )
        .into_any_element();
    MasonryGridItem::new(photo.id, figure)
}

fn items() -> Vec<MasonryGridItem> {
    PHOTOS.iter().map(item_of).collect()
}

pub struct MasonryGridImages {
    key: Key,
}

component!(MasonryGridImages);
ndekoui_gpui::default_new!(MasonryGridImages);

#[allow(dead_code)]
impl MasonryGridImages {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MasonryGridImages {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(48.0)).px_4().py_8())
            .child(
                MasonryGrid::new()
                    .items(items())
                    .column_width(180.0)
                    .max_columns(3)
                    .reveal_on_view(true),
            )
    }
}
