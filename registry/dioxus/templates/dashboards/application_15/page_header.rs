use dioxus::prelude::*;
use ndekoui_dioxus::icons::MenuIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

/// The bar above the overview: the sections button under the `@3xl` step, the title, the badge
/// that says the data is illustrative, and the replay button once the demonstration ends.
#[component]
pub fn PageHeader(
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_menu: EventHandler<()>,
) -> Element {
    rsx! {
        header { class: "flex h-12 shrink-0 items-center gap-2 px-3",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                "data-menu-open": "true",
                aria_label: "Open the sections",
                aria_haspopup: "dialog",
                onclick: move |_| on_open_menu.call(()),
                class: "text-muted-foreground @3xl:hidden",
                MenuIcon {}
            }
            h1 { class: "ps-1 text-sm font-medium", "Overview" }
            Badge { variant: BadgeVariant::Secondary, "Illustrative data" }
            span { class: "ms-auto",
                ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
            }
        }
    }
}
