//! The demos of the actions group, as `app/kit/_demos/actions-demos.tsx`
//! draws them in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, PlusIcon, SearchIcon, SettingsIcon, TrashIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// Every variant on the first row, every size on the second, and a disabled
/// button last.
#[component]
pub fn ButtonDemo() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <Button>"Create project"</Button>
                <Button variant=ButtonVariant::Outline>"Invite people"</Button>
                <Button variant=ButtonVariant::Secondary>"Duplicate"</Button>
                <Button variant=ButtonVariant::Ghost>"Cancel"</Button>
                <Button variant=ButtonVariant::Destructive>
                    <TrashIcon />
                    "Delete project"
                </Button>
                <Button variant=ButtonVariant::Link href="#button-guide">
                    "Read the guide"
                </Button>
            </div>
            <div class="flex flex-wrap items-center justify-center gap-2">
                <Button size=ButtonSize::Sm>"Add task"</Button>
                <Button>"Save changes"</Button>
                <Button size=ButtonSize::Lg>
                    "Start a trial"
                    <ArrowRightIcon />
                </Button>
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    attr:aria-label="Open settings"
                >
                    <SettingsIcon />
                </Button>
                <Button
                    size=ButtonSize::Icon
                    variant=ButtonVariant::Outline
                    attr:aria-label="Search tasks"
                >
                    <SearchIcon />
                </Button>
                <Button size=ButtonSize::IconLg attr:aria-label="New task">
                    <PlusIcon />
                </Button>
                <Button disabled=true>"Publish"</Button>
            </div>
        </div>
    }
}
