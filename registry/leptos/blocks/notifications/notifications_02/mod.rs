pub mod data;
pub mod motion_parts;
pub mod toast_tiles;

use leptos::prelude::*;
use ndekoui_leptos::toast;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::toast_tiles::{ArchiveTile, EstimateTile, ExportTile, InviteTile};

/// Four cards, each raising one kind of toast: a success that confirms an
/// invite, an error that says why and offers a retry, a loading toast that
/// becomes the export's result, and an undo for an archived task.
#[component]
pub fn Notifications02() -> impl IntoView {
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-3xl">
                <div class="flex flex-wrap items-end justify-between gap-3">
                    <div>
                        <h1 class="text-sm font-semibold">"Toasts"</h1>
                        <p class="text-muted-foreground mt-0.5 text-[13px]">
                            "Each toast states what happened, and a failure also says why"
                        </p>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| toast::dismiss_all()
                        class="text-muted-foreground"
                    >
                        "Dismiss all"
                    </Button>
                </div>
                <div class="mt-6 grid gap-4 sm:grid-cols-2">
                    <InviteTile />
                    <EstimateTile />
                    <ExportTile />
                    <ArchiveTile />
                </div>
            </div>
        </div>
    }
}
