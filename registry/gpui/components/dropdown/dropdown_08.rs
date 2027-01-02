use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

struct Shortcut {
    key: Key,
    keys: &'static [&'static str],
}

component!(Shortcut);

impl Shortcut {
    #[track_caller]
    pub fn new(keys: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            keys,
        }
    }
}

impl RenderOnce for Shortcut {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { keys, .. } = self;

        DropdownMenuShortcut::new().child(
            KbdGroup::new().children(
                keys.iter()
                    .copied()
                    .map(|key| Kbd::new().key(key).child(key)),
            ),
        )
    }
}

pub struct Dropdown08 {
    key: Key,
}

component!(Dropdown08);
ndekoui_gpui::default_new!(Dropdown08);

#[allow(dead_code)]
impl Dropdown08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let keys = &["⌘", "E"];
        let keys_2 = &["⌘", "D"];
        let keys_3 = &["⌘", "A"];
        let keys_4 = &["⌘", "⌫"];
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Options")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuItem::new()
                                    .child("Edit")
                                    .child(Shortcut::new(keys)),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .child("Duplicate")
                                    .child(Shortcut::new(keys_2)),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuItem::new()
                                    .child("Archive")
                                    .child(Shortcut::new(keys_3)),
                            )
                            .child(
                                DropdownMenuSub::new()
                                    .child(DropdownMenuSubTrigger::new().child("More"))
                                    .child(
                                        DropdownMenuSubContent::new()
                                            .child(DropdownMenuItem::new().child("Move to project"))
                                            .child(DropdownMenuItem::new().child("Move to folder"))
                                            .child(DropdownMenuSeparator::new())
                                            .child(
                                                DropdownMenuItem::new().child("Advanced options"),
                                            ),
                                    ),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuItem::new().child("Share"))
                            .child(DropdownMenuItem::new().child("Add to favorites")),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .child("Delete")
                            .child(Shortcut::new(keys_4)),
                    ),
            )
    }
}
