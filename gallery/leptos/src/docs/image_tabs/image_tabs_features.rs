//! The trip planner of ndekoui's Image Tabs page, as
//! `app/docs/image-tabs/image-tabs-features.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsDescription, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsTab,
    ImageTabsTitle,
};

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

#[component]
pub fn ImageTabsFeatures() -> impl IntoView {
    let tabs = || {
        FEATURES
            .iter()
            .map(|feature| {
                view! {
                    <ImageTabsTab value=feature.value>
                        <ImageTabsTitle>{feature.title}</ImageTabsTitle>
                        <ImageTabsDescription>{feature.description}</ImageTabsDescription>
                    </ImageTabsTab>
                }
            })
            .collect_view()
    };
    let images = || {
        FEATURES
            .iter()
            .map(|feature| {
                view! { <ImageTabsImage value=feature.value src=feature.src alt=feature.alt /> }
            })
            .collect_view()
    };
    view! {
        <div class="w-full max-w-3xl px-4 py-8">
            <ImageTabs
                default_value="route"
                class="items-center gap-6 md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]"
            >
                <ImageTabsList aria_label="Trip planner features">{tabs()}</ImageTabsList>
                <ImageTabsFrame>{images()}</ImageTabsFrame>
            </ImageTabs>
        </div>
    }
}
