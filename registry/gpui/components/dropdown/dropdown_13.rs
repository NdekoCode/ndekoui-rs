use ndekoui_gpui::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_gpui::menu::MenuLinkItem;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_item;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

pub struct Dropdown13 {
    key: Key,
}

component!(Dropdown13);
ndekoui_gpui::default_new!(Dropdown13);

#[allow(dead_code)]
impl Dropdown13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown13 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Get help")
                    .child(InfoIcon::new()),
            )
            .child(
                DropdownMenuContent::new().child(
                    DropdownMenuGroup::new()
                        .child(DropdownMenuGroupLabel::new().child("Need help?"))
                        .child(
                            MenuLinkItem::new()
                                .look(menu_item())
                                .href("#")
                                .close_on_click(true)
                                .child(BookIcon::new())
                                .child("Documentation"),
                        )
                        .child(
                            MenuLinkItem::new()
                                .look(menu_item())
                                .href("#")
                                .close_on_click(true)
                                .child(LifeBuoyIcon::new())
                                .child("Support"),
                        )
                        .child(
                            MenuLinkItem::new()
                                .look(menu_item())
                                .href("#")
                                .close_on_click(true)
                                .child(MessageCircleMoreIcon::new())
                                .child("Contact us"),
                        ),
                ),
            )
    }
}
