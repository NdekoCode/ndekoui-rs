use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_leptos::position::{Align, Side};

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
pub fn QuickCreateMenu(
    #[prop(into)] is_collapsed: Signal<bool>,
    on_create: Callback<CreateKind>,
) -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let is_tooltip_disabled = Signal::derive(move || !is_collapsed.get());
    // The menu's side is fixed once drawn, so it is drawn again when the rail flips.
    let content = move || {
        let collapsed = is_collapsed.get();
        let side = menu_side_of(collapsed);
        let align = menu_align_of(collapsed);
        let create_task = move |_: MouseEvent| on_create.run(CreateKind::Task);
        let create_project = move |_: MouseEvent| on_create.run(CreateKind::Project);
        let invite_people = move |_: MouseEvent| on_create.run(CreateKind::Invite);
        view! {
            <DropdownMenuContent side=side align=align class="w-52">
                <DropdownMenuItem on_click=create_task>
                    <CircleCheckIcon />
                    "New task"
                    <Kbd class="ml-auto">"C"</Kbd>
                </DropdownMenuItem>
                <DropdownMenuItem on_click=create_project>
                    <FolderPlusIcon />
                    "New project"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=invite_people>
                    <UserRoundPlusIcon />
                    "Invite people"
                </DropdownMenuItem>
            </DropdownMenuContent>
        }
    };
    view! {
        <DropdownMenu>
            <Tooltip disabled=is_tooltip_disabled>
                <TooltipMenuTrigger class=trigger_class attr:aria-label="Create">
                    <PlusIcon />
                </TooltipMenuTrigger>
                <TooltipContent side=Side::Right>"Create"</TooltipContent>
            </Tooltip>
            {content}
        </DropdownMenu>
    }
}
