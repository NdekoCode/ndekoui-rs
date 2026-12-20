//! The live page of ndekoui's Safari page, a dashboard in a window, as
//! `app/docs/safari/safari-block.tsx` draws it.

use leptos::prelude::*;

use crate::components::blocks::dashboards::dashboards_01::Dashboards01;
use crate::components::core::safari::{Safari, SafariMode};

#[component]
pub fn SafariBlock() -> impl IntoView {
    view! {
        <div class="w-full max-w-3xl px-4 py-10">
            <Safari
                url="app.tidewell.studio/overview"
                mode=SafariMode::Simple
                aspect_ratio=1.6
                label="The Tidewell Studio overview in a browser"
            >
                <Dashboards01 />
            </Safari>
        </div>
    }
}
