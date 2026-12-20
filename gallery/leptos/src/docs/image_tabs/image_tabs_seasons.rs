//! The seasons of ndekoui's Image Tabs page, as
//! `app/docs/image-tabs/image-tabs-seasons.tsx` draws them: each picture is
//! uncovered from the side of its tab.

use leptos::prelude::*;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsDescription, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsTab,
    ImageTabsTitle, ImageTabsTransition,
};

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
        alt: "A bright sun over the bay",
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

#[component]
pub fn ImageTabsSeasons() -> impl IntoView {
    let images = || {
        SEASONS
            .iter()
            .map(|season| {
                view! { <ImageTabsImage value=season.value src=season.src alt=season.alt /> }
            })
            .collect_view()
    };
    let tabs = || {
        SEASONS
            .iter()
            .map(|season| {
                view! {
                    <ImageTabsTab value=season.value>
                        <ImageTabsTitle>{season.title}</ImageTabsTitle>
                        <ImageTabsDescription class="tabular-nums">
                            {season.meta}
                        </ImageTabsDescription>
                    </ImageTabsTab>
                }
            })
            .collect_view()
    };
    view! {
        <div class="w-full max-w-3xl px-4 py-8">
            <ImageTabs
                default_value="summer"
                class="items-center gap-6 md:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]"
            >
                <ImageTabsFrame transition=ImageTabsTransition::Clip class="aspect-[4/3]">
                    {images()}
                </ImageTabsFrame>
                <ImageTabsList aria_label="Seasons">{tabs()}</ImageTabsList>
            </ImageTabs>
        </div>
    }
}
