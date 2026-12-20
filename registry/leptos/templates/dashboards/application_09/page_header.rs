use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::PAGE;

/// The title of the overview, the workspace and the week, then the note on
/// the figures, Replay once the round is over, and the way to the requests.
#[component]
pub fn PageHeader(
    #[prop(into)] workspace_name: Signal<&'static str>,
    #[prop(into)] has_requests: Signal<bool>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_review: Callback<()>,
) -> impl IntoView {
    let meta = move || format!("{}, {}", workspace_name.get(), PAGE.meta);
    let has_no_requests = Signal::derive(move || !has_requests.get());
    let review = move |_: MouseEvent| on_review.run(());
    view! {
        <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
            <div class="flex min-w-0 flex-1 basis-48 flex-col gap-0.5">
                <h1 class="truncate text-lg font-semibold text-balance">{PAGE.title}</h1>
                <p class="text-muted-foreground truncate text-xs">{meta}</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Badge variant=BadgeVariant::Secondary>{PAGE.note}</Badge>
                <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    disabled=has_no_requests
                    on_click=review
                >
                    "Review requests"
                </Button>
            </div>
        </div>
    }
}
