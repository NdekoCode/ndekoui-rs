//! The pending invitations, the way the invite sheet lists them: a dashed
//! avatar slot, the state, resend and a revoke that asks twice.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::{
    CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::data::{Invitation, role_label_of};

/// Where a resend stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ResendState {
    Idle,
    Sending,
    Sent,
}

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// The spring `AnimatedSize` resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the list follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SENDING_MS: u64 = 700;

const SENT_MS: u64 = 1400;

const REVOKE_ARMED_MS: u64 = 4000;

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    opacity_transition: Some(PRESENCE_OUT),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(PRESENCE_IN),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_SWAP: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// One card for a list of people: its ring is the only outline, and the
/// rows are separated by space.
pub const LIST_SURFACE: &str = "bg-card hairline-ring ring-border flex flex-col overflow-hidden rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SWAP: &str = "relative inline-flex items-center";

const SWAP_SLOT: &str = "inline-flex max-w-full min-w-0 items-center whitespace-nowrap";

const LINE_SWAP: &str = "text-muted-foreground flex min-w-0 text-xs leading-tight";

const REVOKE: &str = "text-muted-foreground hover:text-destructive-ink min-w-7 px-1.5";

const REVOKE_ARMED: &str = "bg-destructive/10 text-destructive-ink";

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

pub fn icon_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    ICON_SWAP
}

pub fn label_swap_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    LABEL_SWAP
}

pub fn stop(timer: StoredValue<Option<Timer>>) {
    let running = timer.get_value();
    if let Some(running) = running {
        running.clear();
    }
}

/// Runs `task` after `delay_ms`, in place of the task waiting before.
pub fn restart(timer: StoredValue<Option<Timer>>, task: impl FnOnce() + 'static, delay_ms: u64) {
    stop(timer);
    let started = start_timeout(
        move || {
            timer.set_value(None);
            task();
        },
        delay_ms,
    );
    timer.set_value(Some(started));
}

fn resend_glyph_of(state: ResendState) -> AnyView {
    match state {
        ResendState::Sending => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        ResendState::Sent => view! { <CheckIcon class="text-success-foreground" /> }.into_any(),
        ResendState::Idle => view! { <SendIcon /> }.into_any(),
    }
}

fn revoke_face_of(is_armed: bool) -> AnyView {
    if is_armed {
        return view! { "Revoke" }.into_any();
    }
    view! { <TrashIcon /> }.into_any()
}

fn revoke_label_of(is_armed: bool, email: &str) -> String {
    if is_armed {
        return format!("Confirm: revoke the invitation sent to {email}");
    }
    format!("Revoke the invitation sent to {email}")
}

fn revoke_class_of(is_armed: bool) -> String {
    if is_armed {
        return cn(&[REVOKE, REVOKE_ARMED]);
    }
    cn(&[REVOKE])
}

fn line_of(invitation: &Invitation) -> String {
    let role_label = role_label_of(invitation.role);
    let invited_by = invitation.invited_by;
    let sent_label = invitation.sent_label;
    format!("{role_label} · Invited by {invited_by} · {sent_label}")
}

/// The invitation as it is now, or as it last was once it leaves.
fn current_of(invitations: &[Invitation], id: &str, fallback: Invitation) -> Invitation {
    let found = invitations.iter().find(|invitation| invitation.id == id);
    let Some(found) = found else {
        return fallback;
    };
    found.clone()
}

/// One value of a swap, entering and leaving its place.
#[component]
pub fn SwapSlot(
    class: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    children: Children,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {children()}
        </span>
    }
}

/// Someone invited who has not joined: an empty dashed slot with an
/// envelope and a clock.
#[component]
fn PendingAvatar() -> impl IntoView {
    view! {
        <span aria-hidden="true" class="relative inline-flex shrink-0">
            <span class="hairline-border border-foreground/25 text-muted-foreground flex size-8 items-center justify-center rounded-full border-dashed">
                <MailIcon class="size-3.5" />
            </span>
            <span class="bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px">
                <span class="chip-3d flex size-3.5 items-center justify-center rounded-full [--chip:var(--warning)]">
                    <ClockIcon class="size-2" stroke_width=2.75 />
                </span>
            </span>
        </span>
    }
}

/// Sends the invitation again: the glyph goes from the plane to a spinner
/// to a check, then back.
#[component]
fn ResendButton(email: String, on_resend: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = RwSignal::new(ResendState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let variants = Signal::derive(move || icon_swap_of(should_reduce_motion.get()));
    let glyphs = use_swap(state, |state: &ResendState| *state);
    on_cleanup(move || stop(timer));
    let resend = move |_| {
        let is_idle = state.get_untracked() == ResendState::Idle;
        if !is_idle {
            return;
        }
        state.set(ResendState::Sending);
        restart(
            timer,
            move || {
                on_resend.run(());
                state.set(ResendState::Sent);
                restart(timer, move || state.set(ResendState::Idle), SENT_MS);
            },
            SENDING_MS,
        );
    };
    let busy = move || {
        let is_sending = state.get() == ResendState::Sending;
        is_sending.to_string()
    };
    let label = format!("Send the invitation to {email} again");
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=label
            attr:aria-busy=busy
            attr:title="Send again"
            on_click=resend
            class="text-muted-foreground hover:text-foreground"
        >
            <span class=SWAP>
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <SwapSlot class=SWAP_SLOT presence=row.presence motion=variants>
                        {resend_glyph_of(row.item)}
                    </SwapSlot>
                </For>
            </span>
        </Button>
    }
}

/// Revoking asks once more in place, in the destructive ink, and forgets
/// the question after a few seconds.
#[component]
fn RevokeButton(email: String, on_revoke: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_armed = RwSignal::new(false);
    let timer = StoredValue::new(None::<Timer>);
    let variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let faces = use_swap(is_armed, |armed: &bool| *armed);
    on_cleanup(move || stop(timer));
    let press = move |_| {
        if is_armed.get_untracked() {
            on_revoke.run(());
            return;
        }
        is_armed.set(true);
        restart(timer, move || is_armed.set(false), REVOKE_ARMED_MS);
    };
    let disarm = move |_| {
        stop(timer);
        is_armed.set(false);
    };
    let label = move || revoke_label_of(is_armed.get(), &email);
    let classes = Signal::derive(move || revoke_class_of(is_armed.get()));
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            attr:aria-label=label
            on_click=press
            on:blur=disarm
            class=classes
        >
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                <span class=SWAP>
                    <For each=move || faces.rows() key=|row| row.key let:row>
                        <SwapSlot class=SWAP_SLOT presence=row.presence motion=variants>
                            {revoke_face_of(row.item)}
                        </SwapSlot>
                    </For>
                </span>
            </AnimatedSize>
        </Button>
    }
}

/// One invitation, folding open as it joins the list and closing as it
/// leaves.
#[component]
fn InvitationRow(
    first: Invitation,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    invitations: Signal<Vec<Invitation>>,
    is_compact: bool,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let line_variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let email = first.email.clone();
    let resend_email = email.clone();
    let revoke_email = email.clone();
    let invitation_id = first.id.clone();
    let invitation = Memo::new(move |previous: Option<&Invitation>| {
        let kept = previous.cloned();
        let fallback = kept.unwrap_or_else(|| first.clone());
        let id = fallback.id.clone();
        invitations.with(|list| current_of(list, &id, fallback))
    });
    let line = Signal::derive(move || invitation.with(line_of));
    let lines = use_swap(line, String::clone);
    let resend_id = invitation_id.clone();
    let resend = Callback::new(move |()| on_resend.run(resend_id.clone()));
    let revoke = Callback::new(move |()| on_revoke.run(invitation_id.clone()));
    let line_swap = cn(&[SWAP, LINE_SWAP]);
    let pending_chip = (!is_compact).then(|| {
        view! {
            <Chip color="var(--warning)" class="hidden sm:inline-flex">
                <ClockIcon stroke_width=2.25 />
                "Pending"
            </Chip>
        }
    });
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="flex min-h-14 items-center gap-3 py-2 pr-1.5 pl-3">
                <PendingAvatar />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="truncate text-[13px] leading-tight font-medium">{email}</p>
                    <span class=line_swap>
                        <For each=move || lines.rows() key=|row| row.key.clone() let:row>
                            <SwapSlot class=SWAP_SLOT presence=row.presence motion=line_variants>
                                <span class="truncate">{row.item}</span>
                            </SwapSlot>
                        </For>
                    </span>
                </div>
                {pending_chip}
                <div class="flex shrink-0 items-center">
                    <ResendButton email=resend_email on_resend=resend />
                    <RevokeButton email=revoke_email on_revoke=revoke />
                </div>
            </div>
        </li>
    }
}

/// The pending invitations, the way the invite sheet lists them: a dashed
/// avatar slot, the state, resend and a revoke that asks twice.
#[component]
pub fn InvitationList(
    #[prop(into)] invitations: Signal<Vec<Invitation>>,
    #[prop(optional)] is_compact: bool,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let rows = use_presence_list(
        invitations,
        |invitation: &Invitation| invitation.id.clone(),
        PresenceMode::Sync,
    );
    view! {
        <ul class=LIST_SURFACE>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <InvitationRow
                    first=row.item
                    presence=row.presence
                    motion=motion
                    invitations=invitations
                    is_compact=is_compact
                    on_resend=on_resend
                    on_revoke=on_revoke
                />
            </For>
        </ul>
    }
}
