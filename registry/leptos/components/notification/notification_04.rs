use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::parts::collapse::surface_collapse_of;

/// A one-line notice about a change ahead.
#[component]
pub fn Notification04() -> impl IntoView {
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
                class="surface-raised flex w-full max-w-100 items-center gap-3 overflow-hidden rounded-2xl py-2.5 ps-3.5 pe-2"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <StatusOrb tone=StatusOrbTone::Info size=StatusOrbSize::Sm />
                <p class="grow text-[13px] leading-5">
                    "Billing moves to the first of each month from June."
                </p>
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
