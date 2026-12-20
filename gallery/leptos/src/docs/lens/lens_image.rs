//! The landscape of ndekoui's Lens page, as `app/docs/lens/lens-image.tsx`
//! draws it.

use leptos::prelude::*;

use crate::components::core::lens::Lens;

#[component]
pub fn LensImage() -> impl IntoView {
    view! {
        <div class="w-full max-w-md p-4">
            <Lens zoom=2.5 label="Magnifier over a landscape at dusk">
                <img
                    src="/images/scenes/scene-05.svg"
                    alt="Flat landscape of hills under a low sun"
                    class="aspect-[3/2] w-full object-cover"
                    draggable="false"
                />
            </Lens>
        </div>
    }
}
