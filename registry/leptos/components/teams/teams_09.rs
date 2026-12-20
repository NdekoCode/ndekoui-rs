use leptos::prelude::*;
use ndekoui_leptos::icons::CircleAlertIcon;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::selected_mark::SelectedMark;

use super::parts::morph_label::MorphLabel;
use super::parts::team_tile::TeamTile;
use super::parts::teams::{TEAMS, Team, member_count_label_of};

const COMMAND: &str = "bg-card hairline-ring ring-border h-auto w-full max-w-[22rem] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const GEM: &str = "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px] [--gem:var(--destructive)]";

const TRAVEL: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    TRAVEL
}

fn team_by_id(team_id: &str) -> Team {
    let found = TEAMS.iter().find(|team| team.id == team_id);
    if let Some(team) = found {
        return *team;
    }
    TEAMS[0]
}

/// The mark of the current team: it travels from the team it left.
#[component]
fn CurrentMark(group: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(group, transition);
    view! {
        <span node_ref=mark.node() class="flex">
            <SelectedMark label="Current team" />
        </span>
    }
}

/// One team of the list: its tile, its name and its member count, marked
/// when it is the current one.
#[component]
fn TeamItem(
    team: Team,
    team_id: RwSignal<String>,
    mark: TravelGroup,
    travel: Signal<Transition>,
) -> impl IntoView {
    let is_current = move || team_id.with(|current| current == team.id);
    let aria_current = move || is_current().to_string();
    let select_team = move |_: String| team_id.set(team.id.to_string());
    let current_mark = move || {
        let shows = is_current();
        shows.then(|| view! { <CurrentMark group=mark transition=travel /> })
    };
    view! {
        <CommandItem
            value=team.name
            on_select=select_team
            class="h-9"
            attr:aria-current=aria_current
        >
            <TeamTile name=team.name color=team.color />
            <span class="min-w-0 flex-1 truncate">{team.name}</span>
            <span class="text-muted-foreground text-xs tabular-nums">
                {member_count_label_of(team.member_count)}
            </span>
            <span class="flex w-[18px] justify-end">{current_mark}</span>
        </CommandItem>
    }
}

/// Moves an issue to another team: a search over the teams, whose empty
/// state repeats the search and clears it, and a mark that travels to the
/// team picked while the header's team name morphs.
#[component]
pub fn Teams09() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_travel_group();
    let query = RwSignal::new(String::new());
    let team_id = RwSignal::new(TEAMS[0].id.to_string());
    let current = Signal::derive(move || team_id.with(|id| team_by_id(id)));
    let current_id = Signal::derive(move || current.get().id.to_string());
    let travel = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let set_query = move |typed: String| query.set(typed);
    // React draws nothing for an empty text, Leptos a space.
    let shown_query = move || {
        let typed = query.get();
        let has_query = !typed.is_empty();
        has_query.then_some(typed)
    };
    // Drawn where the list mounts, inside the menu whose state the items read.
    let items = move || {
        TEAMS
            .iter()
            .map(|team| view! { <TeamItem team=*team team_id=team_id mark=mark travel=travel /> })
            .collect_view()
    };
    view! {
        <Command label="Move FRN-148 to a team" class=COMMAND>
            <div class="flex items-center gap-2 px-3 pt-3 pb-2 text-xs">
                <span role="img" aria-label="Bug" class=GEM>
                    <CircleAlertIcon stroke_width=2.5 class="size-2.5" />
                </span>
                <span class="text-muted-foreground tabular-nums">"FRN-148"</span>
                <span class="text-muted-foreground">"in"</span>
                <span aria-live="polite" class="font-medium">
                    <MorphLabel value=current_id>{move || current.get().name}</MorphLabel>
                </span>
            </div>
            <CommandInput
                value=query
                on_value_change=set_query
                placeholder="Move to a team"
                aria_label="Find a team"
            />
            <AnimatedSize>
                <CommandList class="max-h-72">
                    <CommandEmpty class="flex flex-col items-center gap-2 py-6">
                        <span>"No team matches “" {shown_query} "”"</span>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            on_click=move |_| query.set(String::new())
                        >
                            "Clear search"
                        </Button>
                    </CommandEmpty>
                    <CommandGroup heading="Teams">{items}</CommandGroup>
                </CommandList>
            </AnimatedSize>
        </Command>
    }
}
