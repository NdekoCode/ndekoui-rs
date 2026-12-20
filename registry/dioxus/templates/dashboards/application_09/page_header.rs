use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::PAGE;

/// The title of the overview, the workspace and the week, then the note on
/// the figures, Replay once the round is over, and the way to the requests.
#[component]
pub fn PageHeader(
    workspace_name: &'static str,
    has_requests: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_review: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
            div { class: "flex min-w-0 flex-1 basis-48 flex-col gap-0.5",
                h1 { class: "truncate text-lg font-semibold text-balance", "{PAGE.title}" }
                p { class: "text-muted-foreground truncate text-xs", "{workspace_name}, {PAGE.meta}" }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Badge { variant: BadgeVariant::Secondary, "{PAGE.note}" }
                ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    disabled: !has_requests,
                    onclick: move |_| on_review.call(()),
                    "Review requests"
                }
            }
        }
    }
}
