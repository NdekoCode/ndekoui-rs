use leptos::prelude::*;
use ndekoui_leptos::icons::{RefreshCwIcon, XIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::parts::collapse::surface_collapse_of;

/// A new version to install now or later.
#[component]
pub fn Notification16() -> impl IntoView {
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
                class="surface-raised flex w-full max-w-100 items-start gap-3 overflow-hidden rounded-2xl p-4"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <StatusOrb
                    tone=StatusOrbTone::Brand
                    glyph=|| view! { <RefreshCwIcon stroke_width=2.25 /> }
                />
                <div class="flex grow flex-col gap-3 pt-1.5">
                    <div class="flex flex-col gap-1 text-[13px] leading-5">
                        <p class="font-medium">"Version 2.4 is ready to install"</p>
                        <p class="text-muted-foreground">
                            "This update fixes sync on slow networks and makes search faster."
                        </p>
                    </div>
                    <div class="flex gap-2">
                        <Button size=ButtonSize::Sm>"Install"</Button>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=dismiss>
                            "Later"
                        </Button>
                    </div>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Dismiss notification"
                    class="text-muted-foreground -me-1.5 -mt-1.5"
                    on_click=dismiss
                >
                    <XIcon />
                </Button>
            </div>
        </Show>
    }
}
