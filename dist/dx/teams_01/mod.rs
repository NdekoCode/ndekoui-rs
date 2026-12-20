use dioxus::prelude::*;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::{CheckIcon, LoaderIcon, PlusIcon};
use ndekoui_dioxus::motion::{Transition, use_layout_slide};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::avatar_stack::AvatarStack;
use self::parts::people::{MEMBERS, Member, member_by_id};
use self::parts::sliding_count::SlidingCount;
use self::parts::swap::Swap;
use self::parts::team_tile::{TeamTile, TileSize};
use self::parts::teams::{TEAMS, Team, member_count_label_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JoinState {
    Idle,
    Joining,
    Joined,
}

const JOIN_DELAY_MS: u64 = 800;

const MORPH: Transition = Transition::spring(0.3, 0.0);

const STACK_LIMIT: usize = 4;

const TEAM: Team = TEAMS[1];

const YOU: Member = MEMBERS[0];

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn join_label_of(state: JoinState) -> &'static str {
    match state {
        JoinState::Joining => "Joining",
        JoinState::Joined => "Joined",
        JoinState::Idle => "Join team",
    }
}

fn join_key_of(state: JoinState) -> &'static str {
    match state {
        JoinState::Joining => "joining",
        JoinState::Joined => "joined",
        JoinState::Idle => "idle",
    }
}

fn join_variant_of(state: JoinState) -> ButtonVariant {
    if state == JoinState::Joined {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Default
}

fn team_members() -> Vec<Member> {
    TEAM.member_ids
        .iter()
        .map(|member_id| member_by_id(member_id))
        .collect()
}

fn members_of(is_joined: bool) -> Vec<Member> {
    let team_members = team_members();
    if !is_joined {
        return team_members;
    }
    let mut members = vec![YOU];
    members.extend(team_members);
    members
}

fn glyph_of(state: JoinState) -> Element {
    match state {
        JoinState::Idle => rsx! {
            PlusIcon {}
        },
        JoinState::Joining => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        JoinState::Joined => rsx! {
            CheckIcon {}
        },
    }
}

/// A team with its member stack, open tasks and time this week, where Join
/// turns into Joined and your face joins the stack.
#[component]
pub fn Teams01() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let name_id = use_id();
    let mut join_state = use_signal(|| JoinState::Idle);
    let slide = use_layout_slide();
    let state = join_state();
    let reduce = should_reduce_motion();
    // The label slides to its new place as the glyph beside it changes.
    slide.follow(join_key_of(state), &morph_of(reduce), reduce);
    let is_joined = state == JoinState::Joined;
    let members = members_of(is_joined);
    let extra_count = TEAM.member_count - TEAM.member_ids.len();
    let member_count = members.len() + extra_count;
    let toggle_join = move |_| {
        let current = *join_state.peek();
        if current == JoinState::Joining {
            return;
        }
        if current == JoinState::Joined {
            join_state.set(JoinState::Idle);
            return;
        }
        join_state.set(JoinState::Joining);
        // The timer belongs to the component: it stops if the card goes.
        start_timeout(move || join_state.set(JoinState::Joined), JOIN_DELAY_MS);
    };
    rsx! {
        article {
            aria_labelledby: name_id.clone(),
            class: "bg-card hairline-ring ring-border flex w-full max-w-[24rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-start gap-3",
                TeamTile { name: TEAM.name, color: TEAM.color, size: TileSize::Lg }
                div { class: "min-w-0 flex-1",
                    h3 { id: name_id, class: "text-sm font-medium", "{TEAM.name}" }
                    p { class: "text-muted-foreground text-xs", "Mobile team · Public" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: join_variant_of(state),
                    aria_pressed: "{is_joined}",
                    onclick: toggle_join,
                    Swap { swap_key: join_key_of(state), {glyph_of(state)} }
                    span {
                        "data-ndekoui-slide-item": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        "{join_label_of(state)}"
                    }
                }
            }
            p { class: "text-muted-foreground text-[13px] leading-5",
                "Builds the field app that inspectors use offline, from the visit checklist to the photo sync."
            }
            div { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-3",
                div { class: "flex items-center gap-2",
                    AvatarStack { members, limit: STACK_LIMIT, extra_count }
                    SlidingCount {
                        value: member_count,
                        format: member_count_label_of,
                        class: "text-muted-foreground text-xs",
                    }
                }
                dl { class: "flex gap-5",
                    div { class: "flex flex-col",
                        dt { class: "text-muted-foreground text-xs", "Open tasks" }
                        dd { class: "text-[13px] font-medium tabular-nums", "9" }
                    }
                    div { class: "flex flex-col",
                        dt { class: "text-muted-foreground text-xs", "This week" }
                        dd { class: "text-[13px] font-medium tabular-nums", "27h 45m" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
