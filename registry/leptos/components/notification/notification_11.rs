use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::parts::collapse::surface_collapse_of;

/// A title, the reason and the action that resolves it.
#[component]
pub fn Notification11() -> impl IntoView {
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
                role="alert"
                class="surface-raised flex w-full max-w-100 items-start gap-3 overflow-hidden rounded-2xl p-4"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <StatusOrb tone=StatusOrbTone::Warning />
                <div class="flex grow flex-col gap-3 pt-1.5">
                    <div class="flex flex-col gap-1 text-[13px] leading-5">
                        <p class="font-medium">"Your trial ends in 3 days"</p>
                        <p class="text-muted-foreground">
                            "Add a payment method to keep your projects and their history after March 14."
                        </p>
                    </div>
                    <div class="flex gap-2">
                        <Button size=ButtonSize::Sm>"Add payment method"</Button>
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
