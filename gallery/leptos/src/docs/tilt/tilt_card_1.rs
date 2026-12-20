//! The film card of ndekoui's Tilt page, as `app/docs/tilt/tilt-card-1.tsx`
//! draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::FilmIcon;

use crate::components::core::tilt::Tilt;

#[component]
pub fn TiltCard1() -> impl IntoView {
    view! {
        <Tilt rotation_factor=8.0 is_revese=true>
            <div class="hairline-ring ring-border bg-card flex max-w-[270px] flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div
                    role="img"
                    aria-label="Still from Night Ferry: a full moon over two bands of water, in flat shapes."
                    class="bg-primary/10 relative h-48 w-full overflow-hidden"
                >
                    <div class="bg-primary/45 absolute top-8 right-10 size-16 rounded-full"></div>
                    <div class="bg-primary/20 absolute bottom-14 left-0 h-6 w-full"></div>
                    <div class="bg-primary/30 absolute bottom-0 left-0 h-14 w-full"></div>
                    <span class="gem-plate absolute bottom-4 left-4 grid size-8 place-items-center rounded-lg [--gem:var(--primary)]">
                        <FilmIcon class="size-4" />
                    </span>
                </div>
                <div class="p-3">
                    <h3 class="text-foreground text-sm leading-snug font-medium">"Night Ferry"</h3>
                    <p class="text-muted-foreground text-xs">"Short film, 2026"</p>
                </div>
            </div>
        </Tilt>
    }
}
