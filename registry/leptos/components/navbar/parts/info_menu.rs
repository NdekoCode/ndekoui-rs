use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_leptos::menu::MenuLinkItem;
use ndekoui_leptos::position::Align;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

/// A help button that opens links to the documentation, support and
/// contact.
#[component]
pub fn InfoMenu() -> impl IntoView {
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
        "text-muted-foreground",
    ]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Open help menu">
                <InfoIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End>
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
