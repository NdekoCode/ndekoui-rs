use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronsUpDownIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};
use crate::components::workspace_switcher::parts::workspace::{
    SWITCH_CHEVRON, SWITCH_TRIGGER, WorkspaceFace,
};

const WORKSPACES: [(&str, &str); 24] = [
    ("Halden", "Business"),
    ("Harbor Freight Co", "Team"),
    ("Kestrel Studio", "Team"),
    ("Pine and Oak", "Free"),
    ("Lumen Books", "Free"),
    ("Northlight Dental", "Team"),
    ("Alder Bakery", "Free"),
    ("Birchfield School", "Business"),
    ("Copper Lane Cafe", "Free"),
    ("Drift Surf Club", "Free"),
    ("Elmhurst Clinic", "Business"),
    ("Fable Toys", "Team"),
    ("Granite Works", "Business"),
    ("Hollow Tree Press", "Free"),
    ("Ivory Piano Rooms", "Free"),
    ("Juniper Garden Care", "Team"),
    ("Larkspur Hotel", "Business"),
    ("Marlow Cycles", "Team"),
    ("Nettle Tea House", "Free"),
    ("Orchard Street Dance", "Free"),
    ("Quarry Climbing", "Team"),
    ("Redwood Movers", "Business"),
    ("Saltmarsh Gallery", "Free"),
    ("Tidewater Boats", "Team"),
];

fn plan_of(name: &str) -> &'static str {
    let found = WORKSPACES.iter().find(|(workspace, _)| *workspace == name);
    match found {
        Some((_, plan)) => plan,
        None => WORKSPACES[0].1,
    }
}

fn hint_of(name: &str) -> String {
    format!("{} plan", plan_of(name))
}

#[component]
fn WorkspaceOption(
    name: &'static str,
    plan: &'static str,
    chosen: RwSignal<String>,
    is_open: RwSignal<bool>,
) -> impl IntoView {
    let is_chosen = move || chosen.get() == name;
    let choose = move |_: String| {
        chosen.set(name.to_string());
        is_open.set(false);
    };
    let plan_text = move || view! { <span class="text-muted-foreground text-xs">{plan}</span> };
    view! {
        <CommandItem value=name on_select=choose>
            <MeshTile seed=name size=MeshTileSize::Sm class="size-5 rounded-sm" />
            <span class="min-w-0 flex-1 truncate">{name}</span>
            <Show when=is_chosen fallback=plan_text>
                <CheckIcon class="size-4" />
                <span class="sr-only">"Open now"</span>
            </Show>
        </CommandItem>
    }
}

#[component]
pub fn WorkspaceSwitcher02() -> impl IntoView {
    let chosen = RwSignal::new("Marlow Cycles".to_string());
    let is_open = RwSignal::new(false);
    let hint = Signal::derive(move || hint_of(&chosen.get()));
    let message = Signal::derive(move || format!("{} is open", chosen.get()));
    let options = move || {
        let options = WORKSPACES.into_iter().map(move |(name, plan)| {
            view! { <WorkspaceOption name=name plan=plan chosen=chosen is_open=is_open /> }
        });
        options.collect_view()
    };
    view! {
        <div class="w-full max-w-72">
            <Popover
                open=is_open
                on_open_change=move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
            >
                <PopoverTrigger class=SWITCH_TRIGGER>
                    <WorkspaceFace name=chosen hint=hint />
                    <ChevronsUpDownIcon class=SWITCH_CHEVRON />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-72 p-0">
                    <Command label="Workspaces">
                        <CommandInput
                            placeholder="Search 24 workspaces"
                            aria_label="Search workspaces"
                        />
                        <CommandList class="max-h-64">
                            <CommandEmpty>"No workspace has that name"</CommandEmpty>
                            <CommandGroup heading="Workspaces">{options()}</CommandGroup>
                        </CommandList>
                    </Command>
                </PopoverContent>
            </Popover>
            <LiveRegion message=message />
        </div>
    }
}
