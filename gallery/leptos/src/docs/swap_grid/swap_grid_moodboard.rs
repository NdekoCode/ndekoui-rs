//! The moodboard of ndekoui's Swap Grid page, as
//! `app/docs/swap-grid/swap-grid-moodboard.tsx` draws it: the picture of the
//! first slot is the cover.

use leptos::prelude::*;

use crate::components::core::swap_grid::{SwapGrid, SwapGridItem, SwapGridSlots};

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
        alt: "Flat illustration of warm hills under a coral sun",
    },
    Scene {
        id: "meadow",
        name: "Meadow",
        src: "/images/scenes/scene-06.svg",
        alt: "Flat illustration of olive hills under a yellow sun",
    },
    Scene {
        id: "mist",
        name: "Mist",
        src: "/images/scenes/scene-04.svg",
        alt: "Flat illustration of grey blue hills under a pale sun",
    },
    Scene {
        id: "night",
        name: "Night",
        src: "/images/scenes/scene-07.svg",
        alt: "Flat illustration of dark hills under the moon at night",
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

fn scene_tile(scene: &Scene) -> impl IntoView + use<> {
    view! {
        <figure class="relative size-full overflow-hidden rounded-xl">
            <img
                src=scene.src
                alt=scene.alt
                draggable="false"
                class="pointer-events-none size-full object-cover"
            />
            <figcaption class="surface-raised absolute bottom-2 left-2 rounded-md px-2 py-0.5 text-xs">
                {scene.name}
            </figcaption>
        </figure>
    }
}

fn item_of(scene: &'static Scene) -> SwapGridItem {
    SwapGridItem {
        id: scene.id.to_string(),
        label: scene.name.to_string(),
        content: (move || scene_tile(scene)).into(),
    }
}

#[component]
pub fn SwapGridMoodboard() -> impl IntoView {
    let items: Vec<SwapGridItem> = SCENES.iter().map(item_of).collect();
    let slots = RwSignal::new(first_slots());
    let keep_slots = Callback::new(move |next: SwapGridSlots| slots.set(next));
    let cover = move || slots.with(|slots| cover_of(slots));
    view! {
        <div class="flex w-full max-w-lg flex-col gap-3">
            <SwapGrid
                aria_label="Moodboard"
                items=items
                columns=3
                default_slots=first_slots()
                on_slots_change=keep_slots
                class="auto-rows-[112px]"
            />
            <p class="text-muted-foreground text-xs">
                "Cover image: " <span class="text-foreground">{cover}</span>
            </p>
        </div>
    }
}
