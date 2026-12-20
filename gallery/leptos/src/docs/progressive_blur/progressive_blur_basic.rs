//! The painting of ndekoui's Progressive Blur page, as
//! `app/docs/progressive-blur/progressive-blur-basic.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::progressive_blur::ProgressiveBlur;

#[component]
pub fn ProgressiveBlurBasic() -> impl IntoView {
    view! {
        <div class="relative my-4 aspect-square w-[300px] overflow-hidden rounded-xl">
            <div
                role="img"
                aria-label="Tide study by Nadia Haddad: a low sun over two bands of sea, in flat shapes."
                class="bg-primary/10 absolute inset-0"
            >
                <div class="bg-primary/45 absolute top-12 left-10 size-32 rounded-full"></div>
                <div class="bg-primary/25 absolute top-28 right-8 size-24 rounded-lg"></div>
                <div class="bg-primary/20 absolute bottom-24 left-0 h-12 w-full"></div>
                <div class="bg-primary/35 absolute bottom-0 left-0 h-24 w-full"></div>
            </div>
            <ProgressiveBlur
                class="pointer-events-none absolute bottom-0 left-0 h-[50%] w-full"
                blur_intensity=6.0
            />
            <div class="absolute bottom-0 left-0">
                <div class="flex flex-col items-start gap-0 px-5 py-4">
                    <p class="text-foreground text-sm font-medium">"Nadia Haddad"</p>
                    <span class="text-muted-foreground mb-2 text-sm">"Tide study, 2025"</span>
                    <p class="text-foreground text-sm">"Gouache on paper. 40 cm by 30 cm"</p>
                </div>
            </div>
        </div>
    }
}
