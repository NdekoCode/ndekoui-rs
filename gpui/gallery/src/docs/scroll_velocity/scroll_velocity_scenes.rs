use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_velocity::{
    ScrollVelocity, ScrollVelocityDirection, ScrollVelocityRow,
};

#[derive(Clone, Copy, PartialEq)]
struct Scene {
    src: &'static str,
    alt: &'static str,
}

const FIRST_ROW: [Scene; 4] = [
    Scene {
        src: "/images/scenes/scene-01.svg",
        alt: "Lavender hills under a yellow sun",
    },
    Scene {
        src: "/images/scenes/scene-02.svg",
        alt: "Green hills under an orange sun",
    },
    Scene {
        src: "/images/scenes/scene-03.svg",
        alt: "Terracotta hills under a red sun",
    },
    Scene {
        src: "/images/scenes/scene-04.svg",
        alt: "Grey hills under a pale sun",
    },
];

const SECOND_ROW: [Scene; 4] = [
    Scene {
        src: "/images/scenes/scene-05.svg",
        alt: "Mauve hills under a pink sun",
    },
    Scene {
        src: "/images/scenes/scene-06.svg",
        alt: "Olive hills under a yellow sun",
    },
    Scene {
        src: "/images/scenes/scene-07.svg",
        alt: "Indigo hills under the moon",
    },
    Scene {
        src: "/images/scenes/scene-08.svg",
        alt: "Blue hills under a yellow sun",
    },
];

fn scene_tile(scene: Scene) -> AnyElement {
    div()
        .id(scene.src)
        .look(
            Look::new()
                .bg(theme().muted)
                .h(rems(7.0))
                .w(rems(11.0))
                .flex_shrink_0()
                .overflow_hidden()
                .rounded(theme().radius_xl),
        )
        .child(
            img(scene.src)
                .look(Look::new().size_full().object_fit(ObjectFit::Cover))
                .aria_label(scene.alt),
        )
        .into_any_element()
}

struct SceneTiles {
    key: Key,
    scenes: [Scene; 4],
}

component!(SceneTiles);

impl SceneTiles {
    #[track_caller]
    pub fn new(scenes: [Scene; 4]) -> Self {
        Self {
            key: Key::here(),
            scenes,
        }
    }
}

impl RenderOnce for SceneTiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { scenes, .. } = self;

        div()
            .look(Look::new().flex().gap_4().py_px())
            .children(scenes.into_iter().map(scene_tile))
    }
}

pub struct ScrollVelocityScenes {
    key: Key,
}

component!(ScrollVelocityScenes);
ndekoui_gpui::default_new!(ScrollVelocityScenes);

#[allow(dead_code)]
impl ScrollVelocityScenes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollVelocityScenes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ScrollVelocity::new()
            .look(Look::new().w_full().gap_4().py_10())
            .lean(false)
            .child(
                ScrollVelocityRow::new()
                    .speed(24.0)
                    .gap(16.0)
                    .content(move || vec![SceneTiles::new(FIRST_ROW).into_any_element()]),
            )
            .child(
                ScrollVelocityRow::new()
                    .speed(24.0)
                    .gap(16.0)
                    .direction(ScrollVelocityDirection::Right)
                    .content(move || vec![SceneTiles::new(SECOND_ROW).into_any_element()]),
            )
    }
}
