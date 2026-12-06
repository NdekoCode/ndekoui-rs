use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::collapse::surface_collapse_of;

const LINK: &str = concat!(
    "text-foreground rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

/// Who invited you to what, with Accept or Decline.
#[component]
pub fn Notification17() -> impl IntoView {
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
                <Avatar class="size-9" seed="Amara Okafor" />
                <div class="flex grow flex-col gap-3">
                    <div class="flex flex-col gap-1 text-[13px] leading-5">
                        <p class="text-muted-foreground">
                            <a href="#" class=LINK>"Amara Okafor"</a>
                            {" "}
                            "invited you to"
                            {" "}
                            <a href="#" class=LINK>"Atlas Redesign"</a>
                            "."
                        </p>
                        <p class="text-muted-foreground text-xs">"2 min ago"</p>
                    </div>
                    <div class="flex gap-2">
                        <Button size=ButtonSize::Sm on_click=dismiss>"Accept"</Button>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=dismiss>
                            "Decline"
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
