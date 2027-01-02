use ndekoui_gpui::icons::{BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

pub struct Dropdown03 {
    key: Key,
}

component!(Dropdown03);
ndekoui_gpui::default_new!(Dropdown03);

#[allow(dead_code)]
impl Dropdown03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Layer options")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuItem::new()
                            .child(CopyPlusIcon::new())
                            .child("Copy"),
                    )
                    .child(DropdownMenuItem::new().child(BoltIcon::new()).child("Edit"))
                    .child(
                        DropdownMenuItem::new()
                            .child(Layers2Icon::new())
                            .child("Group"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(FilesIcon::new())
                            .child("Clone"),
                    ),
            )
    }
}
