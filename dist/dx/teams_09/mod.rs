use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleAlertIcon;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::selected_mark::SelectedMark;

use self::parts::morph_label::MorphLabel;
use self::parts::team_tile::TeamTile;
use self::parts::teams::{TEAMS, Team, member_count_label_of};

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
fn CurrentMark(group: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(group, transition);
    rsx! {
        span {
            class: "flex",
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            SelectedMark { label: "Current team" }
        }
    }
}

/// One team of the list: its tile, its name and its member count, marked
/// when it is the current one.
#[component]
fn TeamItem(
    team: Team,
    is_current: bool,
    team_id: Signal<String>,
    mark: TravelGroup,
    travel: Transition,
) -> Element {
    let mut team_id = team_id;
    let select_team = move |_: String| team_id.set(team.id.to_string());
    let aria_current = is_current.to_string();
    let member_count = member_count_label_of(team.member_count);
    rsx! {
        CommandItem {
            value: team.name,
            on_select: select_team,
            class: "h-9",
            "aria-current": aria_current,
            TeamTile { name: team.name, color: team.color }
            span { class: "min-w-0 flex-1 truncate", "{team.name}" }
            span { class: "text-muted-foreground text-xs tabular-nums", "{member_count}" }
            span { class: "flex w-[18px] justify-end",
                if is_current {
                    CurrentMark { group: mark, transition: travel }
                }
            }
        }
    }
}

/// Moves an issue to another team: a search over the teams, whose empty
/// state repeats the search and clears it, and a mark that travels to the
/// team picked while the header's team name morphs.
#[component]
pub fn Teams09() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_travel_group();
    let mut query = use_signal(String::new);
    let team_id = use_signal(|| TEAMS[0].id.to_string());
    let current = team_by_id(&team_id.read());
    let travel = travel_of(should_reduce_motion());
    let typed = query.read().clone();
    rsx! {
        Command { label: "Move FRN-148 to a team", class: COMMAND,
            div { class: "flex items-center gap-2 px-3 pt-3 pb-2 text-xs",
                span { role: "img", aria_label: "Bug", class: GEM,
                    CircleAlertIcon { stroke_width: 2.5, class: "size-2.5" }
                }
                span { class: "text-muted-foreground tabular-nums", "FRN-148" }
                span { class: "text-muted-foreground", "in" }
                span { "aria-live": "polite", class: "font-medium",
                    MorphLabel { value: current.id, "{current.name}" }
                }
            }
            CommandInput {
                value: typed.clone(),
                on_value_change: move |next: String| query.set(next),
                placeholder: "Move to a team",
                "aria-label": "Find a team",
            }
            AnimatedSize {
                CommandList { class: "max-h-72",
                    CommandEmpty { class: "flex flex-col items-center gap-2 py-6",
                        span { "No team matches “{typed}”" }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| query.set(String::new()),
                            "Clear search"
                        }
                    }
                    CommandGroup { heading: "Teams",
                        for team in TEAMS {
                            TeamItem {
                                key: "{team.id}",
                                team,
                                is_current: team.id == current.id,
                                team_id,
                                mark,
                                travel,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
