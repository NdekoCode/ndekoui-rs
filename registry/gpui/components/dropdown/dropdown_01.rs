use ndekoui_gpui::icons::EllipsisIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

pub struct Dropdown01 {
    key: Key,
}

component!(Dropdown01);
ndekoui_gpui::default_new!(Dropdown01);

#[allow(dead_code)]
impl Dropdown01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("More actions")
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .child(DropdownMenuItem::new().child("Rename"))
                    .child(DropdownMenuItem::new().child("Duplicate"))
                    .child(DropdownMenuItem::new().child("Copy link"))
                    .child(DropdownMenuItem::new().child("Archive")),
            )
    }
}
