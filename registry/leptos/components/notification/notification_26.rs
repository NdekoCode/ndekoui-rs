use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InviteState {
    Pending,
    Joining,
    Joined,
    Declined,
}

const JOIN_DELAY_MS: u64 = 900;

const TEAM_MEMBERS: [Person; 4] = [PEOPLE.amara, PEOPLE.leo, PEOPLE.mei, PEOPLE.tomas];

const MORPH: Transition = Transition::spring(0.3, 0.0);

const INSTANT: Transition = Transition::Instant;

const BLUR_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const BLUR_IN: Transition = Transition::tween(0.18, BLUR_EASE);

const BLUR_OUT: Transition = Transition::tween(0.12, BLUR_EASE);

const BLURRED: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

/// How the answer area swaps between the buttons and a result.
const RESULT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLURRED,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLURRED,
    transition: BLUR_IN,
    delay: 0.0,
    exit_transition: BLUR_OUT,
    exit_delay: 0.0,
};

const SPINNER_CLOSED: Target = Target {
    opacity: Some(0.0),
    width: Some(Length::Px(0.0)),
    ..Target::NONE
};

const SPINNER_OPEN: Target = Target {
    opacity: Some(1.0),
    width: Some(Length::Auto),
    ..Target::NONE
};

const TEAM_CHIP: &str = "bg-foreground/[0.03] hairline-ring ring-border inline-flex items-center gap-2 rounded-lg py-1.5 ps-1.5 pe-2.5";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-[26rem] items-start gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ACTIONS_KEY: &str = "actions";

const JOINED_KEY: &str = "joined";

const DECLINED_KEY: &str = "declined";

fn result_key_of(state: InviteState) -> &'static str {
    match state {
        InviteState::Joined => JOINED_KEY,
        InviteState::Declined => DECLINED_KEY,
        InviteState::Pending | InviteState::Joining => ACTIONS_KEY,
    }
}

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    MORPH
}

fn accept_label_of(state: InviteState) -> &'static str {
    if state == InviteState::Joining {
        return "Joining";
    }
    "Accept"
}

/// The spinner opens beside the label, as wide as its icon.
fn spinner_motion_of(morph: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: SPINNER_CLOSED,
        animate: SPINNER_OPEN,
        exit: SPINNER_CLOSED,
        transition: morph,
        delay: 0.0,
        exit_transition: morph,
        exit_delay: 0.0,
    }
}

/// Whether the invite still waits for an answer.
fn is_asking(state: InviteState) -> bool {
    let key = result_key_of(state);
    key == ACTIONS_KEY
}

/// The state the buttons show: the live one while the invite waits, and
/// the last one once it is answered, so the leaving buttons keep it.
fn use_asked_state(state: Signal<InviteState>) -> Signal<InviteState> {
    let asked = Memo::new(move |previous: Option<&InviteState>| {
        let current = state.get();
        let is_waiting = is_asking(current);
        if is_waiting {
            return current;
        }
        previous.copied().unwrap_or(current)
    });
    asked.into()
}

fn clear_timer(timer: StoredValue<Option<TimeoutHandle>>) {
    let running = timer.try_update_value(Option::take).flatten();
    if let Some(handle) = running {
        handle.clear();
    }
}

/// Starts the wait after which the invite is joined.
fn use_join_timer(on_joined: Callback<()>) -> Callback<()> {
    let timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_timer(timer));
    Callback::new(move |_: ()| {
        let finish = move || {
            timer.try_set_value(None);
            on_joined.run(());
        };
        let delay = Duration::from_millis(JOIN_DELAY_MS);
        let started = set_timeout_with_handle(finish, delay).ok();
        timer.try_set_value(started);
    })
}

#[component]
fn MemberStack() -> impl IntoView {
    let members = TEAM_MEMBERS.iter().map(|member| {
        view! { <Avatar class="ring-card size-5 ring-2" seed=member.name /> }
    });
    let members = members.collect_view();
    view! { <span class="flex -space-x-1.5">{members}</span> }
}

#[component]
fn TeamChip() -> impl IntoView {
    view! {
        <span class=TEAM_CHIP>
            <MeshTile seed="Atlas Redesign" color="var(--info)" class="size-6 rounded-md" />
            <span class="flex flex-col">
                <span class="text-[13px] leading-4 font-medium">"Atlas Redesign"</span>
                <span class="text-muted-foreground text-xs leading-4">
                    "Design team · 6 members"
                </span>
            </span>
            <span class="ms-2">
                <MemberStack />
            </span>
        </span>
    }
}

/// The accept label: a new label starts where the last one stood and
/// settles in its own place, as an element with `layout`.
#[component]
fn AcceptLabel(
    travel: TravelGroup,
    transition: Signal<Transition>,
    label: &'static str,
) -> impl IntoView {
    let moved = use_travel(travel, transition);
    view! { <span node_ref=moved.node()>{label}</span> }
}

#[component]
fn InviteActions(
    state: Signal<InviteState>,
    on_accept: Callback<()>,
    on_decline: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let morph = Signal::derive(move || morph_of(should_reduce_motion.get()));
    let spinner_motion = Signal::derive(move || spinner_motion_of(morph.get()));
    let is_joining = Signal::derive(move || state.get() == InviteState::Joining);
    let accept_label = Memo::new(move |_| accept_label_of(state.get()));
    let spinner = use_presence(is_joining, spinner_motion);
    let label_travel = use_travel_group();
    let joining_text = move || is_joining.get().to_string();
    let accept = move |_| on_accept.run(());
    let decline = move |_| on_decline.run(());
    let label_view = move || {
        let label = accept_label.get();
        view! { <AcceptLabel travel=label_travel transition=morph label=label /> }
    };
    view! {
        <div class="flex gap-2">
            <Button
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                disabled=is_joining
                on_click=decline
            >
                "Decline"
            </Button>
            <Button size=ButtonSize::Sm on_click=accept attr:aria-disabled=joining_text>
                <Show when=move || spinner.is_mounted()>
                    <span
                        class="-ms-0.5 flex overflow-hidden"
                        style=move || spinner.style()
                        node_ref=spinner.node()
                    >
                        <LoaderIcon class="animate-spin" />
                    </span>
                </Show>
                {label_view}
            </Button>
        </div>
    }
}

#[component]
fn JoinedResult(on_undo: Callback<()>) -> impl IntoView {
    let undo = move |_| on_undo.run(());
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex items-center gap-2.5">
                <StatusOrb tone=StatusOrbTone::Success size=StatusOrbSize::Sm />
                <p class="text-[13px] leading-5">
                    "You joined "
                    <span class="font-medium">"Atlas Redesign"</span>
                </p>
            </div>
            <div class="flex gap-2">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>
                    "Open team"
                    <ArrowRightIcon />
                </Button>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                    <RotateCcwIcon />
                    "Undo"
                </Button>
            </div>
        </div>
    }
}

#[component]
fn DeclinedResult(on_undo: Callback<()>) -> impl IntoView {
    let undo = move |_| on_undo.run(());
    view! {
        <div class="flex items-center gap-2.5">
            <StatusOrb tone=StatusOrbTone::Neutral size=StatusOrbSize::Sm />
            <p class="text-muted-foreground text-[13px] leading-5">
                "Invite declined, Amara will be told"
            </p>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=undo
                class="ms-auto"
            >
                <RotateCcwIcon />
                "Undo"
            </Button>
        </div>
    }
}

/// What the answer area shows for one result: the buttons while the invite
/// waits, then what the answer did.
#[component]
fn AnswerRow(
    result_key: &'static str,
    presence: PresenceRow,
    state: Signal<InviteState>,
    on_accept: Callback<()>,
    on_decline: Callback<()>,
    on_undo: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, RESULT_VARIANTS);
    let content = match result_key {
        ACTIONS_KEY => {
            let asked_state = use_asked_state(state);
            view! {
                <InviteActions state=asked_state on_accept=on_accept on_decline=on_decline />
            }
            .into_any()
        }
        JOINED_KEY => view! { <JoinedResult on_undo=on_undo /> }.into_any(),
        _ => view! { <DeclinedResult on_undo=on_undo /> }.into_any(),
    };
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content}
        </div>
    }
}

/// An invitation to a team that is accepted after a short wait, or
/// declined, with a way back from either answer.
#[component]
pub fn Notification26() -> impl IntoView {
    let state = RwSignal::new(InviteState::Pending);
    let state_signal = Signal::from(state);
    let result_key = Memo::new(move |_| result_key_of(state.get()));
    let mark_joined = Callback::new(move |_: ()| state.set(InviteState::Joined));
    let start_joining = use_join_timer(mark_joined);
    let accept = Callback::new(move |_: ()| {
        let is_pending = state.get_untracked() == InviteState::Pending;
        if !is_pending {
            return;
        }
        state.set(InviteState::Joining);
        start_joining.run(());
    });
    let decline = Callback::new(move |_: ()| state.set(InviteState::Declined));
    let undo = Callback::new(move |_: ()| state.set(InviteState::Pending));
    let swap = use_swap(result_key, |key: &&'static str| *key);
    let answer = view! {
        <AnimatedSize>
            <div aria-live="polite" class="relative">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <AnswerRow
                        result_key=row.item
                        presence=row.presence
                        state=state_signal
                        on_accept=accept
                        on_decline=decline
                        on_undo=undo
                    />
                </For>
            </div>
        </AnimatedSize>
    }
    .into_any();
    view! {
        <article aria-label="Invitation from Amara Okafor" class=CARD>
            <SenderAvatar person=PEOPLE.amara kind=NotificationKind::Invite />
            <div class="flex min-w-0 flex-1 flex-col gap-3">
                <div class="flex flex-col gap-0.5">
                    <p class="text-muted-foreground text-[13px] leading-5">
                        <span class="text-foreground font-medium">"Amara Okafor"</span>
                        " "
                        "invited you to join a team as a"
                        " "
                        <span class="text-foreground font-medium">"Member"</span>
                    </p>
                    <p class="text-muted-foreground text-xs tabular-nums">"2m"</p>
                </div>
                <div>
                    <TeamChip />
                </div>
                {answer}
            </div>
        </article>
    }
}
