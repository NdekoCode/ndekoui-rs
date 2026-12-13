use leptos::prelude::*;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::{CheckIcon, LoaderIcon, PlusIcon};
use ndekoui_leptos::motion::{Transition, use_layout_slide};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::avatar_stack::AvatarStack;
use super::parts::people::{MEMBERS, Member, member_by_id};
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};
use super::parts::teams::{TEAMS, Team, member_count_label_of};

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

fn join_key_of(state: JoinState) -> String {
    let key = match state {
        JoinState::Joining => "joining",
        JoinState::Joined => "joined",
        JoinState::Idle => "idle",
    };
    key.to_string()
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

fn glyph_of(state: JoinState) -> AnyView {
    match state {
        JoinState::Idle => view! { <PlusIcon /> }.into_any(),
        JoinState::Joining => view! { <LoaderIcon class="animate-spin" /> }.into_any(),
        JoinState::Joined => view! { <CheckIcon /> }.into_any(),
    }
}

/// A team with its member stack, open tasks and time this week, where Join
/// turns into Joined and your face joins the stack.
#[component]
pub fn Teams01() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let name_id = use_id();
    let join_state = RwSignal::new(JoinState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let slide = use_layout_slide();
    let is_joined = Signal::derive(move || join_state.get() == JoinState::Joined);
    let members = Signal::derive(move || members_of(is_joined.get()));
    let extra_count = TEAM.member_count - TEAM.member_ids.len();
    let member_count = Signal::derive(move || members.with(Vec::len) + extra_count);
    on_cleanup(move || {
        let running = timer.get_value();
        if let Some(running) = running {
            running.clear();
        }
    });
    // The label slides to its new place as the glyph beside it changes.
    let move_to = move |next: JoinState| {
        let morph = morph_of(should_reduce_motion.get_untracked());
        slide.slide_on_change(morph, should_reduce_motion.get_untracked());
        join_state.set(next);
    };
    let toggle_join = move |_| {
        let state = join_state.get_untracked();
        if state == JoinState::Joining {
            return;
        }
        if state == JoinState::Joined {
            move_to(JoinState::Idle);
            return;
        }
        move_to(JoinState::Joining);
        let started = start_timeout(
            move || {
                timer.set_value(None);
                move_to(JoinState::Joined);
            },
            JOIN_DELAY_MS,
        );
        timer.set_value(Some(started));
    };
    let swap_key = Signal::derive(move || join_key_of(join_state.get()));
    let variant = Signal::derive(move || join_variant_of(join_state.get()));
    let labelled_by = name_id.clone();
    view! {
        <article
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex w-full max-w-[24rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-start gap-3">
                <TeamTile name=TEAM.name color=TEAM.color size=TileSize::Lg />
                <div class="min-w-0 flex-1">
                    <h3 id=name_id class="text-sm font-medium">
                        {TEAM.name}
                    </h3>
                    <p class="text-muted-foreground text-xs">"Mobile team · Public"</p>
                </div>
                <Button
                    size=ButtonSize::Sm
                    variant=variant
                    attr:aria-pressed=move || is_joined.get().to_string()
                    on_click=toggle_join
                >
                    <Swap swap_key=swap_key>{move || glyph_of(join_state.get())}</Swap>
                    <span node_ref=slide.item()>{move || join_label_of(join_state.get())}</span>
                </Button>
            </div>
            <p class="text-muted-foreground text-[13px] leading-5">
                "Builds the field app that inspectors use offline, from the visit checklist to the photo sync."
            </p>
            <div class="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
                <div class="flex items-center gap-2">
                    <AvatarStack members=members limit=STACK_LIMIT extra_count=extra_count />
                    <SlidingCount
                        value=member_count
                        format=member_count_label_of
                        class="text-muted-foreground text-xs"
                    />
                </div>
                <dl class="flex gap-5">
                    <div class="flex flex-col">
                        <dt class="text-muted-foreground text-xs">"Open tasks"</dt>
                        <dd class="text-[13px] font-medium tabular-nums">"9"</dd>
                    </div>
                    <div class="flex flex-col">
                        <dt class="text-muted-foreground text-xs">"This week"</dt>
                        <dd class="text-[13px] font-medium tabular-nums">"27h 45m"</dd>
                    </div>
                </dl>
            </div>
        </article>
    }
}
