use ndekoui_gpui::icons::{ArchiveIcon, ChevronDownIcon, PlusIcon, Share2Icon, TrashIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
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

pub struct Dropdown09 {
    key: Key,
}

component!(Dropdown09);
ndekoui_gpui::default_new!(Dropdown09);

#[allow(dead_code)]
impl Dropdown09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let framework = use_signal(window, cx, || "nextjs".to_string());
        let has_email_notifications = use_signal(window, cx, || false);
        let has_push_notifications = use_signal(window, cx, || true);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let keys = &["⌘", "N"];
        let checked = has_email_notifications();
        let checked_2 = has_push_notifications();
        let keys_2 = &["⌘", "⌫"];
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Project")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuItem::new()
                            .child(PlusIcon::new())
                            .child("New")
                            .child(Shortcut::new(keys)),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuSub::new()
                                    .child(
                                        DropdownMenuSubTrigger::new()
                                            .inset(true)
                                            .child("Framework"),
                                    )
                                    .child(
                                        DropdownMenuSubContent::new().child(
                                            DropdownMenuRadioGroup::new()
                                                .value(framework())
                                                .on_value_change(move |value: String| {
                                                    framework.set(value)
                                                })
                                                .child(
                                                    DropdownMenuRadioItem::new()
                                                        .value("nextjs")
                                                        .close_on_click(true)
                                                        .child("Next.js"),
                                                )
                                                .child(
                                                    DropdownMenuRadioItem::new()
                                                        .value("sveltekit")
                                                        .close_on_click(true)
                                                        .disabled(true)
                                                        .child("SvelteKit"),
                                                )
                                                .child(
                                                    DropdownMenuRadioItem::new()
                                                        .value("remix")
                                                        .close_on_click(true)
                                                        .child("Remix"),
                                                )
                                                .child(
                                                    DropdownMenuRadioItem::new()
                                                        .value("astro")
                                                        .close_on_click(true)
                                                        .child("Astro"),
                                                ),
                                        ),
                                    ),
                            )
                            .child(
                                DropdownMenuSub::new()
                                    .child(
                                        DropdownMenuSubTrigger::new()
                                            .inset(true)
                                            .child("Notifications"),
                                    )
                                    .child(
                                        DropdownMenuSubContent::new()
                                            .child(
                                                DropdownMenuCheckboxItem::new()
                                                    .checked(checked)
                                                    .on_checked_change(move |value: bool| {
                                                        has_email_notifications.set(value)
                                                    })
                                                    .child("Email"),
                                            )
                                            .child(
                                                DropdownMenuCheckboxItem::new()
                                                    .checked(checked_2)
                                                    .on_checked_change(move |value: bool| {
                                                        has_push_notifications.set(value)
                                                    })
                                                    .child("Push"),
                                            ),
                                    ),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuItem::new()
                                    .child(Share2Icon::new())
                                    .child("Share"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .child(ArchiveIcon::new())
                                    .child("Archive"),
                            ),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .child(TrashIcon::new())
                            .child("Delete")
                            .child(Shortcut::new(keys_2)),
                    ),
            )
    }
}
