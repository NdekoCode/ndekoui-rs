use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, UndoIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace,
};

struct Workspace {
    name: &'static str,
    seen: &'static str,
}

static WORKSPACES: [Workspace; 9] = [
    Workspace {
        name: "Alder Bakery",
        seen: "In March",
    },
    Workspace {
        name: "Elmhurst Clinic",
        seen: "Last month",
    },
    Workspace {
        name: "Halden",
        seen: "Just now",
    },
    Workspace {
        name: "Harbor Freight Co",
        seen: "20 min ago",
    },
    Workspace {
        name: "Juniper Garden Care",
        seen: "Last week",
    },
    Workspace {
        name: "Kestrel Studio",
        seen: "Yesterday",
    },
    Workspace {
        name: "Larkspur Hotel",
        seen: "In June",
    },
    Workspace {
        name: "Lumen Books",
        seen: "Never opened",
    },
    Workspace {
        name: "Pine and Oak",
        seen: "On Monday",
    },
];

const FIRST_RECENT: [&str; 3] = ["Halden", "Harbor Freight Co", "Kestrel Studio"];

const RECENT_COUNT: usize = 3;

fn seen_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    match found {
        Some(workspace) => workspace.seen,
        None => WORKSPACES[0].seen,
    }
}

fn moved_to_front(recent: &[&'static str], name: &'static str) -> Vec<&'static str> {
    let mut next = vec![name];
    let others = recent.iter().copied().filter(|other| *other != name);
    next.extend(others);
    next.truncate(RECENT_COUNT);
    next
}

fn rest_of(recent: &[&'static str]) -> Vec<&'static str> {
    let names = WORKSPACES.iter().map(|workspace| workspace.name);
    let rest = names.filter(|name| !recent.contains(name));
    rest.collect()
}

fn time_of(index: usize, name: &str) -> &'static str {
    if index == 0 {
        return "Open now";
    }
    seen_of(name)
}

const KEY: &str = "text-muted-foreground ml-auto text-xs";

#[component]
pub fn WorkspaceSwitcher07() -> impl IntoView {
    let recent = RwSignal::new(FIRST_RECENT.to_vec());
    let current = Signal::derive(move || {
        let first = recent.with(|recent| recent.first().copied());
        let name = first.unwrap_or(FIRST_RECENT[0]);
        name.to_string()
    });
    let previous = Signal::derive(move || {
        let second = recent.with(|recent| recent.get(1).copied());
        second.unwrap_or(FIRST_RECENT[0])
    });
    let message = Signal::derive(move || format!("{} is open", current.get()));
    let open_workspace = move |name: &'static str| {
        let next = recent.with_untracked(|recent| moved_to_front(recent, name));
        recent.set(next);
    };
    let recent_rows = move || {
        let names = recent.get().into_iter().enumerate();
        let rows = names.map(move |(index, name)| {
            view! {
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| open_workspace(name)>
                    <MeshTile seed=name size=MeshTileSize::Sm class="size-5 rounded-sm" />
                    <span class="min-w-0 flex-1 truncate">{name}</span>
                    <span class=KEY>{time_of(index, name)}</span>
                </DropdownMenuItem>
            }
        });
        rows.collect_view()
    };
    let other_rows = move || {
        let names = recent.with(|recent| rest_of(recent)).into_iter();
        let rows = names.map(move |name| {
            view! {
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| open_workspace(name)>
                    <MeshTile seed=name size=MeshTileSize::Sm class="size-5 rounded-sm" />
                    <span class="min-w-0 flex-1 truncate">{name}</span>
                </DropdownMenuItem>
            }
        });
        rows.collect_view()
    };
    view! {
        <div class="flex w-full max-w-72 flex-col gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=current hint="Open now" />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="max-h-80 w-72 overflow-y-auto">
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>"Recent"</DropdownMenuGroupLabel>
                        {recent_rows}
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuGroupLabel>"All the others"</DropdownMenuGroupLabel>
                        {other_rows}
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button
                variant=ButtonVariant::Ghost
                class="text-muted-foreground self-start"
                on_click=move |_: ev::MouseEvent| open_workspace(previous.get_untracked())
            >
                <UndoIcon />
                "Back to "
                {move || previous.get()}
            </Button>
            <LiveRegion message=message />
        </div>
    }
}
