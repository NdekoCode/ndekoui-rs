use ndekoui_gpui::icons::{
    BoltIcon, ChevronDownIcon, CopyPlusIcon, FilesIcon, Layers2Icon, TrashIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger,
};

pub struct Dropdown05 {
    key: Key,
}

component!(Dropdown05);
ndekoui_gpui::default_new!(Dropdown05);

#[allow(dead_code)]
impl Dropdown05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Component")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Selection"))
                            .child(
                                DropdownMenuItem::new()
                                    .child(CopyPlusIcon::new())
                                    .child("Copy"),
                            )
                            .child(DropdownMenuItem::new().child(BoltIcon::new()).child("Edit")),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Layers"))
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
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .child(TrashIcon::new())
                            .child("Delete"),
                    ),
            )
    }
}
