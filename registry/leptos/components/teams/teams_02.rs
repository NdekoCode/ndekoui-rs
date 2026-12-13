use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PlusIcon, SettingsIcon, UsersIcon};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::parts::morph_label::MorphLabel;
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;
use super::parts::team_tile::TeamTile;
use super::parts::teams::{TEAMS, Team, member_count_label_of};

const TRIGGER: &str = "inline-flex h-8 max-w-full cursor-pointer items-center gap-2 rounded-full bg-card ps-1 pe-2.5 text-[13px] font-medium outline-none hairline-ring ring-foreground/12 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-colors duration-150 hover:bg-foreground/[0.03] focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.04] dark:bg-foreground/[0.04]";

fn count_of(count: usize) -> String {
    count.to_string()
}

fn trigger_label_of(team: Team) -> String {
    let members = member_count_label_of(team.member_count);
    format!("Team: {}, {members}. Switch team", team.name)
}

fn team_by_id(team_id: &str) -> Team {
    let found = TEAMS.iter().find(|team| team.id == team_id);
    if let Some(team) = found {
        return *team;
    }
    TEAMS[0]
}

/// One team of the menu: its tile, its name and its member count.
#[component]
fn TeamRow(team: Team) -> impl IntoView {
    view! {
        <TeamTile name=team.name color=team.color />
        <span class="min-w-0 flex-1 truncate">{team.name}</span>
        <span class="text-muted-foreground text-xs tabular-nums">
            {team.member_count} <span class="sr-only">" members"</span>
        </span>
    }
}

/// A pill with the current team that opens every team with its tile and
/// member count, the picked one marked.
#[component]
pub fn Teams02() -> impl IntoView {
    let current_id = RwSignal::new(TEAMS[0].id.to_string());
    let current = Signal::derive(move || current_id.with(|team_id| team_by_id(team_id)));
    let selected = Signal::derive(move || current_id.get());
    let trigger_label = move || trigger_label_of(current.get());
    let member_count = Signal::derive(move || current.get().member_count);
    let switch_team = move |value: String| {
        let is_team = TEAMS.iter().any(|team| team.id == value);
        if is_team {
            current_id.set(value);
        }
    };
    let current_tile = move || {
        let team = current.get();
        view! { <TeamTile name=team.name color=team.color /> }
    };
    let team_rows = move || {
        TEAMS
            .iter()
            .map(|team| {
                view! {
                    <DropdownMenuRadioItem value=team.id close_on_click=true class="h-9">
                        <TeamRow team=*team />
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=trigger_label class=TRIGGER>
                <Swap swap_key=selected>{current_tile}</Swap>
                <MorphLabel value=selected>{move || current.get().name}</MorphLabel>
                <SlidingCount
                    value=member_count
                    format=count_of
                    class="text-muted-foreground text-xs font-normal"
                />
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-72">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Teams"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=selected on_value_change=switch_team>
                        {team_rows}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem>
                    <SettingsIcon />
                    "Settings of "
                    {move || current.get().name}
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <UsersIcon />
                    "All teams"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <PlusIcon />
                    "Create team"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
