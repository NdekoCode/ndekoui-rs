use ndekoui_gpui::icons::{CopyIcon, EllipsisIcon, LinkIcon, PencilIcon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

pub struct DropdownMenuDemo {
    key: Key,
}

component!(DropdownMenuDemo);
ndekoui_gpui::default_new!(DropdownMenuDemo);

#[allow(dead_code)]
impl DropdownMenuDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DropdownMenuDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label("Project actions")
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .child(
                        DropdownMenuItem::new()
                            .child(PencilIcon::new())
                            .child("Rename")
                            .child(DropdownMenuShortcut::new().child("R")),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(CopyIcon::new())
                            .child("Duplicate"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(LinkIcon::new())
                            .child("Copy link"),
                    )
                    .child(
                        DropdownMenuSub::new()
                            .child(DropdownMenuSubTrigger::new().child("Move to"))
                            .child(
                                DropdownMenuSubContent::new()
                                    .child(DropdownMenuItem::new().child("Design"))
                                    .child(DropdownMenuItem::new().child("Engineering"))
                                    .child(DropdownMenuItem::new().child("Marketing")),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuCheckboxItem::new()
                            .default_checked(true)
                            .child("Show completed tasks"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(DropdownMenuLabel::new().child("Sort by"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .default_value("updated")
                            .child(
                                DropdownMenuRadioItem::new()
                                    .value("updated")
                                    .child("Last updated"),
                            )
                            .child(DropdownMenuRadioItem::new().value("name").child("Name")),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .child(TrashIcon::new())
                            .child("Delete project"),
                    ),
            )
    }
}
