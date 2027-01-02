use ndekoui_gpui::icons::{BookIcon, InfoIcon, LifeBuoyIcon, MessageCircleMoreIcon};
use ndekoui_gpui::menu::MenuLinkItem;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_item;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuTrigger,
};

pub struct InfoMenu {
    key: Key,
}

component!(InfoMenu);
ndekoui_gpui::default_new!(InfoMenu);

#[allow(dead_code)]
impl InfoMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InfoMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
            Look::new().text_color(theme().muted_foreground),
        ]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label("Open help menu")
                    .child(InfoIcon::new()),
            )
            .child(
                DropdownMenuContent::new().align(Align::End).child(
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
