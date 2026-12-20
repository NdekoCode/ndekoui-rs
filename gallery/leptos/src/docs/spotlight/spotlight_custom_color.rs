//! The coloured light of ndekoui's Spotlight page, as
//! `app/docs/spotlight/spotlight-custom-color.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::spotlight::Spotlight;

#[component]
pub fn SpotlightCustomColor() -> impl IntoView {
    view! {
        <div class="hairline-ring ring-border bg-card relative aspect-video h-[200px] rounded-xl">
            <Spotlight class="from-info via-info/60 to-info/20 blur-xl" size=64.0 />
            <div class="absolute inset-0">
                <svg class="h-full w-full">
                    <defs>
                        <pattern
                            id="grid-pattern"
                            width="8"
                            height="8"
                            patternUnits="userSpaceOnUse"
                        >
                            <path
                                xmlns="http://www.w3.org/2000/svg"
                                d="M0 4H4M4 4V0M4 4H8M4 4V8"
                                stroke="currentColor"
                                stroke-opacity="0.3"
                                class="stroke-card"
                            />
                            <rect
                                x="3"
                                y="3"
                                width="2"
                                height="2"
                                fill="currentColor"
                                fill-opacity="0.25"
                                class="fill-card"
                            />
                        </pattern>
                    </defs>
                    <rect width="100%" height="100%" fill="url(#grid-pattern)" />
                </svg>
            </div>
        </div>
    }
}
