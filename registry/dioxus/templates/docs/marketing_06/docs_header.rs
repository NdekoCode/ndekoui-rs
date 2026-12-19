use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MenuIcon;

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
    is_home: bool,
    pressed: Option<&'static str>,
    can_replay: bool,
    on_open_home: EventHandler<()>,
    on_open_menu: EventHandler<()>,
    on_replay: EventHandler<()>,
) -> Element {
    let is_pressed = pressed == Some("brand");
    let pressed_look = pressed_quiet_of(is_pressed);
    let home_class = cn(&[HOME_LINK, FOCUS_RING, pressed_look]);
    let open_home = move |event: MouseEvent| {
        event.prevent_default();
        on_open_home.call(());
    };
    rsx! {
        header { class: "hairline-b border-border flex h-14 shrink-0 items-center gap-3 px-4 @2xl:px-6",
            if !is_home {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Open the docs menu",
                    "data-sheet-trigger": "true",
                    onclick: move |_| on_open_menu.call(()),
                    class: "text-muted-foreground -ms-1.5 @3xl:hidden",
                    MenuIcon {}
                }
            }
            a {
                href: "#home",
                aria_current: current_of(is_home),
                onclick: open_home,
                class: home_class,
                CompanyMark { seed: PRODUCT.name, size: CompanyMarkSize::Lg }
                "{PRODUCT.name}"
                span { class: "text-muted-foreground font-normal", "Docs" }
            }
            Badge { variant: BadgeVariant::Secondary, class: "tabular-nums", "{PRODUCT.version}" }
            span { class: "flex-1" }
            ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
        }
    }
}
