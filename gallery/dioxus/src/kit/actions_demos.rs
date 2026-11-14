//! The demos of the actions group, as `app/kit/_demos/actions-demos.tsx`
//! draws them in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, PlusIcon, SearchIcon, SettingsIcon, TrashIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// Every variant on the first row, every size on the second, and a disabled
/// button last.
#[component]
pub fn ButtonDemo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-4",
            div { class: "flex flex-wrap items-center justify-center gap-2",
                Button { "Create project" }
                Button { variant: ButtonVariant::Outline, "Invite people" }
                Button { variant: ButtonVariant::Secondary, "Duplicate" }
                Button { variant: ButtonVariant::Ghost, "Cancel" }
                Button { variant: ButtonVariant::Destructive,
                    TrashIcon {}
                    "Delete project"
                }
                Button { variant: ButtonVariant::Link, href: "#button-guide", "Read the guide" }
            }
            div { class: "flex flex-wrap items-center justify-center gap-2",
                Button { size: ButtonSize::Sm, "Add task" }
                Button { "Save changes" }
                Button { size: ButtonSize::Lg,
                    "Start a trial"
                    ArrowRightIcon {}
                }
                Button {
                    size: ButtonSize::IconSm,
                    variant: ButtonVariant::Ghost,
                    aria_label: "Open settings",
                    SettingsIcon {}
                }
                Button {
                    size: ButtonSize::Icon,
                    variant: ButtonVariant::Outline,
                    aria_label: "Search tasks",
                    SearchIcon {}
                }
                Button { size: ButtonSize::IconLg, aria_label: "New task", PlusIcon {} }
                Button { disabled: true, "Publish" }
            }
        }
    }
}
