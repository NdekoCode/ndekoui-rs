//! The harbour of ndekoui's Progressive Blur page, as
//! `app/docs/progressive-blur/progressive-blur-hover.tsx` draws it: the blur
//! and the caption show under the pointer.

use leptos::prelude::*;

use crate::components::core::progressive_blur::ProgressiveBlur;

const REVEALED: &str = "opacity:1;transition:opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)";

const HIDDEN: &str = "opacity:0;transition:opacity 200ms cubic-bezier(0.23, 1, 0.32, 1)";

fn reveal_style_of(is_hover: bool) -> &'static str {
    if is_hover {
        return REVEALED;
    }
    HIDDEN
}

#[component]
pub fn ProgressiveBlurHover() -> impl IntoView {
    let is_hover = RwSignal::new(false);
    let is_mounted = RwSignal::new(false);
    // As motion does, the server draws the blur and the caption shown, and
    // they fade out once the page has them.
    Effect::new(move |_| {
        request_animation_frame(move || {
            let _ = is_mounted.try_set(true);
        });
    });
    let reveal_style = Signal::derive(move || {
        if !is_mounted.get() {
            return None;
        }
        let style = reveal_style_of(is_hover.get());
        Some(style.to_string())
    });

    view! {
        <div
            class="relative my-4 aspect-square h-[300px] overflow-hidden rounded-xl"
            on:mouseenter=move |_| is_hover.set(true)
            on:mouseleave=move |_| is_hover.set(false)
        >
            <div
                role="img"
                aria-label="Harbour at dusk by Kofi Boateng: a pier, two boats and a setting sun, in flat shapes."
                class="bg-success/10 absolute inset-0"
            >
                <div class="bg-success/40 absolute top-16 right-12 size-28 rounded-full"></div>
                <div class="bg-success/25 absolute bottom-28 left-0 h-10 w-full"></div>
                <div class="bg-success/35 absolute bottom-0 left-0 h-28 w-full"></div>
                <div class="bg-success/60 absolute bottom-24 left-10 h-3 w-40 rounded-full"></div>
                <div class="bg-success/50 absolute bottom-28 left-16 h-6 w-12 rounded-md"></div>
            </div>
            <ProgressiveBlur
                class="pointer-events-none absolute bottom-0 left-0 h-[75%] w-full"
                blur_intensity=0.5
                layer_style=reveal_style
            />
            <div class="absolute bottom-0 left-0" style=move || reveal_style.get()>
                <div class="flex flex-col items-start gap-0 px-5 py-4">
                    <p class="text-foreground text-sm font-medium">"Kofi Boateng"</p>
                    <span class="text-muted-foreground text-sm">"Harbour at dusk"</span>
                </div>
            </div>
        </div>
    }
}
