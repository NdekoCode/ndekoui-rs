//! The two rows of pictures of ndekoui's Scroll Velocity page, as
//! `app/docs/scroll-velocity/scroll-velocity-scenes.tsx` draws them: they
//! run opposite ways, without leaning.

use dioxus::prelude::*;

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

fn scene_tile(scene: Scene) -> Element {
    rsx! {
        div {
            key: "{scene.src}",
            class: "bg-muted h-28 w-44 shrink-0 overflow-hidden rounded-xl",
            img {
                src: scene.src,
                alt: scene.alt,
                width: "176",
                height: "112",
                loading: "lazy",
                class: "size-full object-cover",
            }
        }
    }
}

#[component]
fn SceneTiles(scenes: [Scene; 4]) -> Element {
    rsx! {
        div {
            class: "flex gap-4 py-px",
            {scenes.into_iter().map(scene_tile)}
        }
    }
}

#[component]
pub fn ScrollVelocityScenes() -> Element {
    rsx! {
        ScrollVelocity {
            lean: false,
            class: "w-full gap-4 py-10",
            ScrollVelocityRow {
                speed: 24.0,
                gap: 16.0,
                SceneTiles {
                    scenes: FIRST_ROW,
                }
            }
            ScrollVelocityRow {
                speed: 24.0,
                gap: 16.0,
                direction: ScrollVelocityDirection::Right,
                SceneTiles {
                    scenes: SECOND_ROW,
                }
            }
        }
    }
}
