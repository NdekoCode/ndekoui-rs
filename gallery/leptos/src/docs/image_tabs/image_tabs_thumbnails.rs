//! The photo strip of ndekoui's Image Tabs page, as
//! `app/docs/image-tabs/image-tabs-thumbnails.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::core::image_tabs::{
    ImageTabs, ImageTabsFrame, ImageTabsImage, ImageTabsList, ImageTabsListVariant, ImageTabsTab,
    ImageTabsTransition,
};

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

#[component]
pub fn ImageTabsThumbnails() -> impl IntoView {
    let images = || {
        PHOTOS
            .iter()
            .map(|photo| {
                view! { <ImageTabsImage value=photo.value src=photo.src alt=photo.label /> }
            })
            .collect_view()
    };
    let tabs = || {
        PHOTOS
            .iter()
            .map(|photo| {
                view! {
                    <ImageTabsTab value=photo.value aria_label=photo.label>
                        <img src=photo.src alt="" draggable="false" class="size-full object-cover" />
                    </ImageTabsTab>
                }
            })
            .collect_view()
    };
    view! {
        <div class="w-full max-w-xl px-4 py-8">
            <ImageTabs
                default_value="harbour"
                orientation=Orientation::Horizontal
                class="gap-3"
            >
                <ImageTabsFrame transition=ImageTabsTransition::Clip>{images()}</ImageTabsFrame>
                <ImageTabsList variant=ImageTabsListVariant::Thumbnails aria_label="Photos">
                    {tabs()}
                </ImageTabsList>
            </ImageTabs>
        </div>
    }
}
