use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MenuIcon;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::PRODUCT;

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

fn current_of(is_home: bool) -> Option<&'static str> {
    if is_home {
        return Some("page");
    }
    None
}

/// The bar above the docs: the menu that opens the sidebar on narrow screens, the product's mark
/// that leads home, its version and the replay button.
#[component]
pub fn DocsHeader(
    #[prop(into)] is_home: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] can_replay: Signal<bool>,
    on_open_home: Callback<()>,
    on_open_menu: Callback<()>,
    on_replay: Callback<()>,
) -> impl IntoView {
    let home_class = move || {
        let is_pressed = pressed.get() == Some("brand");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[HOME_LINK, FOCUS_RING, pressed_look])
    };
    let open_home = move |event: MouseEvent| {
        event.prevent_default();
        on_open_home.run(());
    };
    let open_menu = move |_: MouseEvent| on_open_menu.run(());
    view! {
        <header class="hairline-b border-border flex h-14 shrink-0 items-center gap-3 px-4 @2xl:px-6">
            <Show when=move || !is_home.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Open the docs menu"
                    attr:data-sheet-trigger="true"
                    on_click=open_menu
                    class="text-muted-foreground -ms-1.5 @3xl:hidden"
                >
                    <MenuIcon />
                </Button>
            </Show>
            <a
                href="#home"
                aria-current=move || current_of(is_home.get())
                on:click=open_home
                class=home_class
            >
                <CompanyMark seed=PRODUCT.name.to_string() size=CompanyMarkSize::Lg />
                {PRODUCT.name}
                <span class="text-muted-foreground font-normal">"Docs"</span>
            </a>
            <Badge variant=BadgeVariant::Secondary class="tabular-nums">
                {PRODUCT.version}
            </Badge>
            <span class="flex-1"></span>
            <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
        </header>
    }
}
