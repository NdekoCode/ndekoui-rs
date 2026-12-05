use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArchiveIcon, ChevronDownIcon, PlusIcon, Share2Icon, TrashIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

fn key_of(key: &'static str) -> impl IntoView + use<> {
    view! { <Kbd>{key}</Kbd> }
}

#[component]
fn Shortcut(keys: &'static [&'static str]) -> impl IntoView {
    let keys = keys.iter().copied().map(key_of);
    let keys = keys.collect_view();
    view! {
        <DropdownMenuShortcut>
            <KbdGroup>{keys}</KbdGroup>
        </DropdownMenuShortcut>
    }
}

/// Icons, shortcuts and submenus holding a radio group and checkboxes.
#[component]
pub fn Dropdown09() -> impl IntoView {
    let framework = RwSignal::new("nextjs".to_string());
    let has_email_notifications = RwSignal::new(false);
    let has_push_notifications = RwSignal::new(true);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let keys = &["⌘", "N"];
    let value = Signal::derive(move || framework.get());
    let checked = Signal::derive(move || has_email_notifications.get());
    let checked_2 = Signal::derive(move || has_push_notifications.get());
    let keys_2 = &["⌘", "⌫"];
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class>
                "Project"
                <ChevronDownIcon class="-me-1 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuItem>
                    <PlusIcon />
                    "New"
                    <Shortcut keys=keys />
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger inset=true>"Framework"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuRadioGroup
                                value=value
                                on_value_change=move |value: String| framework.set(value)
                            >
                                <DropdownMenuRadioItem value="nextjs" close_on_click=true>
                                    "Next.js"
                                </DropdownMenuRadioItem>
                                <DropdownMenuRadioItem
                                    value="sveltekit"
                                    close_on_click=true
                                    disabled=true
                                >
                                    "SvelteKit"
                                </DropdownMenuRadioItem>
                                <DropdownMenuRadioItem value="remix" close_on_click=true>
                                    "Remix"
                                </DropdownMenuRadioItem>
                                <DropdownMenuRadioItem value="astro" close_on_click=true>
                                    "Astro"
                                </DropdownMenuRadioItem>
                            </DropdownMenuRadioGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger inset=true>"Notifications"</DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuCheckboxItem
                                checked=checked
                                on_checked_change=move |value: bool| has_email_notifications.set(value)
                            >
                                "Email"
                            </DropdownMenuCheckboxItem>
                            <DropdownMenuCheckboxItem
                                checked=checked_2
                                on_checked_change=move |value: bool| has_push_notifications.set(value)
                            >
                                "Push"
                            </DropdownMenuCheckboxItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Share2Icon />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <ArchiveIcon />
                        "Archive"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                    <TrashIcon />
                    "Delete"
                    <Shortcut keys=keys_2 />
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
