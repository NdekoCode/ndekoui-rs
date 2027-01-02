use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::swap_grid::{SwapGrid, SwapGridItem, SwapGridSlots};

#[derive(Clone)]
struct Scene {
    id: &'static str,
    name: &'static str,
    src: &'static str,
    alt: &'static str,
}

const SCENES: [Scene; 4] = [
    Scene {
        id: "dawn",
        name: "Dawn",
        src: "/images/scenes/scene-03.svg",
        alt: "A high ridge under a clear sky",
    },
    Scene {
        id: "meadow",
        name: "Meadow",
        src: "/images/scenes/scene-06.svg",
        alt: "Low dunes at dusk",
    },
    Scene {
        id: "mist",
        name: "Mist",
        src: "/images/scenes/scene-04.svg",
        alt: "A pale valley between hills",
    },
    Scene {
        id: "night",
        name: "Night",
        src: "/images/scenes/scene-07.svg",
        alt: "A full moon over a dark ridge",
    },
];

const LAYOUT: [Option<&str>; 6] = [
    Some("dawn"),
    Some("meadow"),
    Some("mist"),
    None,
    Some("night"),
    None,
];

const NO_COVER: &str = "No cover yet";

fn first_slots() -> SwapGridSlots {
    LAYOUT.iter().map(|slot| slot.map(str::to_string)).collect()
}

fn cover_of(slots: &[Option<String>]) -> &'static str {
    let first_id = slots.first().and_then(Option::as_deref);
    let scene = SCENES.iter().find(|scene| Some(scene.id) == first_id);
    scene.map_or(NO_COVER, |scene| scene.name)
}

fn scene_tile(scene: &Scene) -> AnyElement {
    div()
        .look(
            Look::new()
                .relative()
                .size_full()
                .overflow_hidden()
                .rounded(theme().radius_xl),
        )
        .child(
            img(scene.src)
                .look(
                    Look::new()
                        .pointer_events_none()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                )
                .aria_label(scene.alt),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .surface_raised()
                        .absolute()
                        .bottom_2()
                        .left_2()
                        .rounded(theme().radius_md)
                        .px_2()
                        .py_0p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(scene.name),
        )
        .into_any_element()
}

fn item_of(scene: &Scene) -> SwapGridItem {
    SwapGridItem {
        id: scene.id.to_string(),
        label: scene.name.to_string(),
        content: scene_tile(&scene),
    }
}

pub struct SwapGridMoodboard {
    key: Key,
}

component!(SwapGridMoodboard);
ndekoui_gpui::default_new!(SwapGridMoodboard);

#[allow(dead_code)]
impl SwapGridMoodboard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SwapGridMoodboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items: Vec<SwapGridItem> = SCENES.iter().map(item_of).collect();
        let slots = use_signal(window, cx, first_slots);
        let cover = cover_of(&slots.read());
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_3(),
            )
            .child(
                SwapGrid::new()
                    .row_height(px(112.0))
                    .aria_label("Moodboard")
                    .items(items)
                    .columns(3)
                    .default_slots(first_slots())
                    .on_slots_change(move |next: SwapGridSlots| slots.set(next)),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Cover image: ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground))
                            .child(cover),
                    ),
            )
    }
}
