//! The sync card of ndekoui's Border Beam page, as
//! `app/docs/border-beam/border-beam-sync.tsx` draws it: the beam stops
//! with the sync.

use leptos::prelude::*;
use ndekoui_leptos::icons::RefreshCwIcon;

use crate::components::core::border_beam::BorderBeam;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn status_of(is_syncing: bool) -> &'static str {
    if is_syncing {
        return "Syncing 1,204 files from the shared drive";
    }
    "Sync paused, 316 files left"
}

fn action_of(is_syncing: bool) -> &'static str {
    if is_syncing {
        return "Pause sync";
    }
    "Resume sync"
}

#[component]
pub fn BorderBeamSync() -> impl IntoView {
    let is_syncing = RwSignal::new(true);
    let toggle_sync = move |_| is_syncing.update(|syncing| *syncing = !*syncing);

    view! {
        <div class="bg-card hairline-ring ring-border relative flex w-full max-w-sm items-center gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <span class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg">
                <RefreshCwIcon class="size-4" />
            </span>
            <div class="min-w-0 flex-1">
                <p class="text-sm font-medium">"Design library"</p>
                <p aria-live="polite" class="text-muted-foreground truncate text-xs">
                    {move || status_of(is_syncing.get())}
                </p>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=Callback::new(toggle_sync)
            >
                {move || action_of(is_syncing.get())}
            </Button>
            <BorderBeam active=is_syncing duration=5.0 />
        </div>
    }
}
