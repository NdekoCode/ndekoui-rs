use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleCheckIcon, FolderPlusIcon, PlusIcon, UserRoundPlusIcon};
use ndekoui_leptos::position::Align;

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
pub fn QuickCreateMenu(on_create: Callback<CreateKind>) -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let create_task = move |_: MouseEvent| on_create.run(CreateKind::Task);
    let create_project = move |_: MouseEvent| on_create.run(CreateKind::Project);
    let invite_people = move |_: MouseEvent| on_create.run(CreateKind::Invite);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label="Create">
                <PlusIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-52">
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
        </DropdownMenu>
    }
}
