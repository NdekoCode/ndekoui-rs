use leptos::prelude::*;
use ndekoui_leptos::icons::{LayoutGridIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

use super::parts::info_menu::InfoMenu;
use super::parts::notification_menu::NotificationMenu;
use super::parts::search_field::SearchField;
use super::parts::settings_menu::SettingsMenu;

/// A dashboard bar: search, a test mode switch, apps, help,
/// notifications, settings and a create button.
#[component]
pub fn Navbar16() -> impl IntoView {
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <SearchField container_class="flex-1" class="max-w-xs" />
                <div class="flex items-center gap-4">
                    <Label class="max-md:hidden">
                        "Test mode"
                        <Switch default_checked=true />
                    </Label>
                    <div class="flex items-center gap-1">
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            attr:aria-label="Open apps"
                            class="text-muted-foreground"
                        >
                            <LayoutGridIcon />
                        </Button>
                        <InfoMenu />
                        <NotificationMenu />
                        <SettingsMenu />
                    </div>
                    <Button size=ButtonSize::Icon attr:aria-label="Create item">
                        <PlusIcon />
                    </Button>
                </div>
            </div>
        </header>
    }
}
