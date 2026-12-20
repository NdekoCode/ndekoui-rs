use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_dioxus::position::{Align, Side};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger};

/// What the create menu makes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateKind {
    Task,
    Project,
    Invite,
}

fn menu_side_of(is_collapsed: bool) -> Side {
    if is_collapsed {
        return Side::Right;
    }
    Side::Bottom
}

fn menu_align_of(is_collapsed: bool) -> Align {
    if is_collapsed {
        return Align::Start;
    }
    Align::End
}

/// The plus button beside the search: a new task, a new project or an invitation. On the rail
/// it names itself in a tooltip and its menu opens to the right.
#[component]
pub fn QuickCreateMenu(is_collapsed: bool, on_create: EventHandler<CreateKind>) -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let menu_side = menu_side_of(is_collapsed);
    let menu_align = menu_align_of(is_collapsed);
    rsx! {
        DropdownMenu {
            Tooltip { disabled: !is_collapsed,
                TooltipMenuTrigger { class: trigger_class, aria_label: "Create", PlusIcon {} }
                TooltipContent { side: Side::Right, "Create" }
            }
            DropdownMenuContent { side: menu_side, align: menu_align, class: "w-52",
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
