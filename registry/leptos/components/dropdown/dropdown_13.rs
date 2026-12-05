use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_leptos::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

/// Links to documentation, support and contact.
#[component]
pub fn Dropdown13() -> impl IntoView {
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="Get help">
                <InfoIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Need help?"</DropdownMenuGroupLabel>
                    <MenuLinkItem href="#" close_on_click=true class=MENU_ITEM>
                        <BookIcon />
                        "Documentation"
                    </MenuLinkItem>
                    <MenuLinkItem href="#" close_on_click=true class=MENU_ITEM>
                        <LifeBuoyIcon />
                        "Support"
                    </MenuLinkItem>
                    <MenuLinkItem href="#" close_on_click=true class=MENU_ITEM>
                        <MessageCircleMoreIcon />
                        "Contact us"
                    </MenuLinkItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
