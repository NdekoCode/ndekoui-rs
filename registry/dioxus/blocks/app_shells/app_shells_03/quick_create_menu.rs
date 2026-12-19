use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_dioxus::position::Align;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

/// What the create menu makes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateKind {
    Task,
    Project,
    Invite,
}

/// The plus button beside the search: a new task, a new project or an invitation.
#[component]
pub fn QuickCreateMenu(on_create: EventHandler<CreateKind>) -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, aria_label: "Create", PlusIcon {} }
            DropdownMenuContent { align: Align::End, class: "w-52",
                DropdownMenuItem { onclick: move |_| on_create.call(CreateKind::Task),
                    CircleCheckIcon {}
                    "New task"
                    Kbd { class: "ml-auto", "C" }
                }
                DropdownMenuItem { onclick: move |_| on_create.call(CreateKind::Project),
                    FolderPlusIcon {}
                    "New project"
                }
                DropdownMenuItem { onclick: move |_| on_create.call(CreateKind::Invite),
                    UserRoundPlusIcon {}
                    "Invite people"
                }
            }
        }
    }
}
