//! The dark window of ndekoui's Safari page, as
//! `app/docs/safari/safari-dark.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::safari::Safari;

#[component]
pub fn SafariDark() -> impl IntoView {
    view! {
        <div class="w-full max-w-2xl px-4 py-10">
            <div class="dark">
                <Safari
                    url="tidewell.studio/night-shift"
                    image_src="/images/scenes/scene-07.svg"
                    label="The Night shift page of Tidewell Studio in a dark browser"
                />
            </div>
        </div>
    }
}
