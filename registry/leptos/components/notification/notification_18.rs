use leptos::prelude::*;
use ndekoui_leptos::icons::{RadioIcon, XIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::parts::collapse::surface_collapse_of;

/// An upcoming live event with a reminder button.
#[component]
pub fn Notification18() -> impl IntoView {
    let is_visible = RwSignal::new(true);
    let should_reduce_motion = use_prefers_reduced_motion();
    let leave_variants = move || surface_collapse_of(should_reduce_motion.get());
    let presence = use_presence(
        Signal::derive(move || is_visible.get()),
        Signal::derive(leave_variants),
    );
    let dismiss = move |_| is_visible.set(false);
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                role="status"
                class="surface-raised flex w-full max-w-100 items-center gap-3 overflow-hidden rounded-2xl py-3 ps-4 pe-2"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <StatusOrb
                    tone=StatusOrbTone::Brand
                    glyph=|| view! { <RadioIcon stroke_width=2.25 /> }
                />
                <div class="flex grow items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5">
                        <p class="text-[13px] leading-5 font-medium">"Live in 27 hours"</p>
                        <p class="text-muted-foreground text-xs">"November 20 at 8:00 PM"</p>
                    </div>
                    <Button size=ButtonSize::Sm>"Notify me"</Button>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Dismiss notification"
                    class="text-muted-foreground"
                    on_click=dismiss
                >
                    <XIcon />
                </Button>
            </div>
        </Show>
    }
}
