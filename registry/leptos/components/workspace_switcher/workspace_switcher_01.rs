use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, SettingsIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace, count_text,
};

struct Workspace {
    name: &'static str,
    members: u32,
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        members: 18,
    },
    Workspace {
        name: "Harbor Freight Co",
        members: 6,
    },
    Workspace {
        name: "Side projects",
        members: 1,
    },
];

fn hint_of(name: &str) -> String {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    let workspace = found.unwrap_or(&WORKSPACES[0]);
    count_text(workspace.members, "member", "members")
}

#[component]
pub fn WorkspaceSwitcher01() -> impl IntoView {
    let chosen = RwSignal::new(WORKSPACES[0].name.to_string());
    let hint = Signal::derive(move || hint_of(&chosen.get()));
    let message = Signal::derive(move || format!("{} is open", chosen.get()));
    let open_settings = move |_: ev::MouseEvent| {
        toast::message(
            "The workspace settings would open here",
            ToastOptions::new(),
        );
    };
    let options = || {
        let options = WORKSPACES.iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.name close_on_click=true>
                    <MeshTile
                        seed=option.name
                        size=MeshTileSize::Sm
                        class="size-5 rounded-sm"
                    />
                    <span class="min-w-0 flex-1 truncate">{option.name}</span>
                </DropdownMenuRadioItem>
            }
        });
        options.collect_view()
    };
    view! {
        <div class="w-full max-w-64">
            <DropdownMenu>
                <DropdownMenuTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=chosen hint=hint />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-64">
                    <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        value=chosen
                        on_value_change=move |next: String| chosen.set(next)
                    >
                        {options()}
                    </DropdownMenuRadioGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=open_settings>
                        <SettingsIcon />
                        "Workspace settings"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <LiveRegion message=message />
        </div>
    }
}
