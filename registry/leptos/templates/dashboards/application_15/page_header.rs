use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

/// The bar above the overview: the menu button on a narrow page, the title and the replay.
#[component]
pub fn PageHeader(
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_open_menu: Callback<()>,
) -> impl IntoView {
    let open_menu = move |_: ev::MouseEvent| on_open_menu.run(());
    view! {
        <header class="flex h-12 shrink-0 items-center gap-2 px-3">
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:data-menu-open="true"
                attr:aria-label="Open the sections"
                attr:aria-haspopup="dialog"
                on_click=open_menu
                class="text-muted-foreground @3xl:hidden"
            >
                <MenuIcon />
            </Button>
            <h1 class="ps-1 text-sm font-medium">"Overview"</h1>
            <Badge variant=BadgeVariant::Secondary>"Illustrative data"</Badge>
            <span class="ms-auto">
                <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
            </span>
        </header>
    }
}
