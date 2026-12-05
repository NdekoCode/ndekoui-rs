use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArchiveIcon, ChevronDownIcon, PlusIcon, Share2Icon, TrashIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

#[component]
fn Shortcut(keys: &'static [&'static str]) -> Element {
    rsx! {
        DropdownMenuShortcut {
            KbdGroup {
                for key in keys.iter().copied() {
                    Kbd { key: "{key}", "{key}" }
                }
            }
        }
    }
}

/// Icons, shortcuts and submenus holding a radio group and checkboxes.
#[component]
pub fn Dropdown09() -> Element {
    let mut framework = use_signal(|| "nextjs".to_string());
    let mut has_email_notifications = use_signal(|| false);
    let mut has_push_notifications = use_signal(|| true);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let keys = &["⌘", "N"];
    let checked = has_email_notifications();
    let checked_2 = has_push_notifications();
    let keys_2 = &["⌘", "⌫"];
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class,
                "Project"
                ChevronDownIcon { class: "-me-1 opacity-60" }
            }
            DropdownMenuContent {
                DropdownMenuItem {
                    PlusIcon {
                    }
                    "New"
                    Shortcut { keys }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { inset: true, "Framework" }
                        DropdownMenuSubContent {
                            DropdownMenuRadioGroup {
                                value: "{framework()}",
                                on_value_change: move |value: String| framework.set(value),
                                DropdownMenuRadioItem { value: "nextjs", close_on_click: true, "Next.js" }
                                DropdownMenuRadioItem {
                                    value: "sveltekit",
                                    close_on_click: true,
                                    disabled: true,
                                    "SvelteKit"
                                }
                                DropdownMenuRadioItem { value: "remix", close_on_click: true, "Remix" }
                                DropdownMenuRadioItem { value: "astro", close_on_click: true, "Astro" }
                            }
                        }
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger { inset: true, "Notifications" }
                        DropdownMenuSubContent {
                            DropdownMenuCheckboxItem {
                                checked,
                                on_checked_change: move |value: bool| has_email_notifications.set(value),
                                "Email"
                            }
                            DropdownMenuCheckboxItem {
                                checked: checked_2,
                                on_checked_change: move |value: bool| has_push_notifications.set(value),
                                "Push"
                            }
                        }
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuGroup {
                    DropdownMenuItem {
                        Share2Icon {
                        }
                        "Share"
                    }
                    DropdownMenuItem {
                        ArchiveIcon {
                        }
                        "Archive"
                    }
                }
                DropdownMenuSeparator {
                }
                DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                    TrashIcon {
                    }
                    "Delete"
                    Shortcut { keys: keys_2 }
                }
            }
        }
    }
}
