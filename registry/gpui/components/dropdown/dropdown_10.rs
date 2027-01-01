use ndekoui_gpui::icons::CircleUserRoundIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

pub struct Dropdown10 {
    key: Key,
}

component!(Dropdown10);
ndekoui_gpui::default_new!(Dropdown10);

#[allow(dead_code)]
impl Dropdown10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Open account menu")
                    .child(CircleUserRoundIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().max_w_64())
                    .child(
                        DropdownMenuLabel::new()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child("Signed in as")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .truncate()
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .child("keith.kennedy@example.com"),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuItem::new().child("Profile"))
                            .child(DropdownMenuItem::new().child("Settings"))
                            .child(DropdownMenuItem::new().child("Billing")),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(DropdownMenuItem::new().child("Log out")),
            )
    }
}
