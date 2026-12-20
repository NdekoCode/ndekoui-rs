use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_presence, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::time::wait_ms;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::animated_size::AnimatedSize;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::mesh_tile::MeshTile;
use crate::components::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use self::parts::people::{PEOPLE, Person};
use self::parts::sender_avatar::{NotificationKind, SenderAvatar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InviteState {
    Pending,
    Joining,
    Joined,
    Declined,
}

/// What the answer area shows: a result's key, with the state it was drawn
/// in, which a leaving result keeps.
#[derive(Clone, Copy, PartialEq)]
struct Answer {
    key: &'static str,
    state: InviteState,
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

fn answer_of(state: InviteState) -> Answer {
    let key = result_key_of(state);
    Answer { key, state }
}

fn key_of_answer(answer: &Answer) -> &'static str {
    answer.key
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

fn stop(mut timer: CopyValue<Option<Task>>) {
    let running = timer.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Waits `JOIN_DELAY_MS`, then marks the invite joined.
async fn finish_joining(mut state: Signal<InviteState>, mut timer: CopyValue<Option<Task>>) {
    wait_ms(JOIN_DELAY_MS).await;
    timer.set(None);
    state.set(InviteState::Joined);
}

#[component]
fn MemberStack() -> Element {
    rsx! {
        span { class: "flex -space-x-1.5",
            for member in TEAM_MEMBERS {
                Avatar {
                    key: "{member.id}",
                    class: "ring-card size-5 ring-2",
                    seed: member.name,
                }
            }
        }
    }
}

#[component]
fn TeamChip() -> Element {
    rsx! {
        span { class: TEAM_CHIP,
            MeshTile {
                seed: "Atlas Redesign",
                color: "var(--info)",
                class: "size-6 rounded-md",
            }
            span { class: "flex flex-col",
                span { class: "text-[13px] leading-4 font-medium", "Atlas Redesign" }
                span { class: "text-muted-foreground text-xs leading-4", "Design team · 6 members" }
            }
            span { class: "ms-2", MemberStack {} }
        }
    }
}

/// The accept label: a new label starts where the last one stood and
/// settles in its own place, as an element with `layout`.
#[component]
fn AcceptLabel(travel: TravelGroup, transition: Transition, label: &'static str) -> Element {
    let moved = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            {label}
        }
    }
}

#[component]
fn InviteActions(
    state: InviteState,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let morph = morph_of(should_reduce_motion());
    let is_joining = state == InviteState::Joining;
    let accept_label = accept_label_of(state);
    let spinner = use_presence(is_joining, spinner_motion_of(morph));
    let label_travel = use_travel_group();
    let joining_text = is_joining.to_string();
    rsx! {
        div { class: "flex gap-2",
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                disabled: is_joining,
                onclick: move |_| on_decline.call(()),
                "Decline"
            }
            Button {
                size: ButtonSize::Sm,
                onclick: move |_| on_accept.call(()),
                aria_disabled: joining_text,
                if spinner.is_mounted() {
                    span {
                        class: "-ms-0.5 flex overflow-hidden",
                        style: spinner.style(),
                        "data-ndekoui-presence": spinner.mark(),
                        onmounted: move |event| spinner.on_mounted(event),
                        LoaderIcon { class: "animate-spin" }
                    }
                }
                // A new label is a new element, as React's `key` makes it.
                {
                    rsx! {
                        AcceptLabel {
                            key: "{accept_label}",
                            travel: label_travel,
                            transition: morph,
                            label: accept_label,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn JoinedResult(on_undo: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex items-center gap-2.5",
                StatusOrb { tone: StatusOrbTone::Success, size: StatusOrbSize::Sm }
                p { class: "text-[13px] leading-5",
                    "You joined "
                    span { class: "font-medium", "Atlas Redesign" }
                }
            }
            div { class: "flex gap-2",
                Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline,
                    "Open team"
                    ArrowRightIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_undo.call(()),
                    RotateCcwIcon {}
                    "Undo"
                }
            }
        }
    }
}

#[component]
fn DeclinedResult(on_undo: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5",
            StatusOrb { tone: StatusOrbTone::Neutral, size: StatusOrbSize::Sm }
            p { class: "text-muted-foreground text-[13px] leading-5",
                "Invite declined, Amara will be told"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| on_undo.call(()),
                class: "ms-auto",
                RotateCcwIcon {}
                "Undo"
            }
        }
    }
}

/// What the answer area shows for one result: the buttons while the invite
/// waits, then what the answer did.
#[component]
fn AnswerRow(
    answer: Answer,
    presence: PresenceRow,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
    on_undo: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, RESULT_VARIANTS);
    let content = match answer.key {
        ACTIONS_KEY => rsx! {
            InviteActions { state: answer.state, on_accept, on_decline }
        },
        JOINED_KEY => rsx! {
            JoinedResult { on_undo }
        },
        _ => rsx! {
            DeclinedResult { on_undo }
        },
    };
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// An invitation to a team that is accepted after a short wait, or
/// declined, with a way back from either answer.
#[component]
pub fn Notification26() -> Element {
    let mut state = use_signal(|| InviteState::Pending);
    let mut timer = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || stop(timer));
    let accept = move |_: ()| {
        let is_pending = *state.peek() == InviteState::Pending;
        if !is_pending {
            return;
        }
        state.set(InviteState::Joining);
        let task = spawn(finish_joining(state, timer));
        timer.set(Some(task));
    };
    let decline = move |_: ()| state.set(InviteState::Declined);
    let undo = move |_: ()| state.set(InviteState::Pending);
    let answer = answer_of(state());
    let list = use_swap(&answer, key_of_answer);
    let rows = list.rows();
    rsx! {
        article { aria_label: "Invitation from Amara Okafor", class: CARD,
            SenderAvatar { person: PEOPLE.amara, kind: NotificationKind::Invite }
            div { class: "flex min-w-0 flex-1 flex-col gap-3",
                div { class: "flex flex-col gap-0.5",
                    p { class: "text-muted-foreground text-[13px] leading-5",
                        span { class: "text-foreground font-medium", "Amara Okafor" }
                        " "
                        "invited you to join a team as a"
                        " "
                        span { class: "text-foreground font-medium", "Member" }
                    }
                    p { class: "text-muted-foreground text-xs tabular-nums", "2m" }
                }
                div { TeamChip {} }
                AnimatedSize {
                    div { aria_live: "polite", class: "relative",
                        for row in rows {
                            AnswerRow {
                                key: "{row.key}",
                                answer: row.item,
                                presence: row.presence,
                                on_accept: accept,
                                on_decline: decline,
                                on_undo: undo,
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
