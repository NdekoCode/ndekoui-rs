//! The picture of ndekoui's Safari page, as
//! `app/docs/safari/safari-picture.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::safari::Safari;

#[component]
pub fn SafariPicture() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl px-4 py-10",
            Safari {
                url: "https://tidewell.studio",
                image_src: "/images/scenes/scene-04.svg",
                label: "The Tidewell Studio home page in a browser",
            }
        }
    }
}
