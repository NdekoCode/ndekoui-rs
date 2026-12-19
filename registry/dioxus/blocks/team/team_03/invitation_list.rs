//! The pending invitations, the way the invite sheet lists them: a dashed
//! avatar slot, the state, resend and a revoke that asks twice.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::icons::{
    CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::data::{Invitation, role_label_of};

/// Where a resend stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

pub fn stop(mut timer: CopyValue<Option<Timer>>) {
    let running = timer.take();
    if let Some(running) = running {
        running.clear();
    }
}

/// Runs `task` after `delay_ms`, in place of the task waiting before. The
/// timer stops with the component that started it.
pub fn restart(mut timer: CopyValue<Option<Timer>>, task: impl FnOnce() + 'static, delay_ms: u64) {
    stop(timer);
    let started = start_timeout(
        move || {
            timer.set(None);
            task();
        },
        delay_ms,
    );
    timer.set(Some(started));
}

fn resend_key_of(state: &ResendState) -> &'static str {
    match state {
        ResendState::Idle => "idle",
        ResendState::Sending => "sending",
        ResendState::Sent => "sent",
    }
}

fn resend_glyph_of(state: ResendState) -> Element {
    match state {
        ResendState::Sending => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        ResendState::Sent => rsx! {
            CheckIcon { class: "text-success-foreground" }
        },
        ResendState::Idle => rsx! {
            SendIcon {}
        },
    }
}

fn revoke_face_of(is_armed: bool) -> Element {
    if is_armed {
        return rsx! { "Revoke" };
    }
    rsx! {
        TrashIcon {}
    }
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

/// One value of a swap, entering and leaving its place.
#[component]
pub fn SwapSlot(
    class: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Element,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}

/// Someone invited who has not joined: an empty dashed slot with an
/// envelope and a clock.
#[component]
fn PendingAvatar() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "relative inline-flex shrink-0",
            span { class: "hairline-border border-foreground/25 text-muted-foreground flex size-8 items-center justify-center rounded-full border-dashed",
                MailIcon { class: "size-3.5" }
            }
            span { class: "bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px",
                span { class: "chip-3d flex size-3.5 items-center justify-center rounded-full [--chip:var(--warning)]",
                    ClockIcon { class: "size-2", stroke_width: 2.75 }
                }
            }
        }
    }
}

/// Sends the invitation again: the glyph goes from the plane to a spinner
/// to a check, then back.
#[component]
fn ResendButton(email: String, on_resend: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut state = use_signal(|| ResendState::Idle);
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    let variants = icon_swap_of(should_reduce_motion());
    let current = state();
    let glyphs = use_swap(&current, resend_key_of);
    let glyph_rows = glyphs.rows();
    let resend = move |_| {
        let is_idle = *state.peek() == ResendState::Idle;
        if !is_idle {
            return;
        }
        state.set(ResendState::Sending);
        restart(
            timer,
            move || {
                on_resend.call(());
                state.set(ResendState::Sent);
                restart(timer, move || state.set(ResendState::Idle), SENT_MS);
            },
            SENDING_MS,
        );
    };
    let is_sending = current == ResendState::Sending;
    let label = format!("Send the invitation to {email} again");
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: label,
            aria_busy: "{is_sending}",
            title: "Send again",
            onclick: resend,
            class: "text-muted-foreground hover:text-foreground",
            span { class: SWAP,
                for row in glyph_rows {
                    SwapSlot {
                        key: "{row.key}",
                        class: SWAP_SLOT,
                        presence: row.presence,
                        motion: variants,
                        {resend_glyph_of(row.item)}
                    }
                }
            }
        }
    }
}

/// Revoking asks once more in place, in the destructive ink, and forgets
/// the question after a few seconds.
#[component]
fn RevokeButton(email: String, on_revoke: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_armed = use_signal(|| false);
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    let variants = label_swap_of(should_reduce_motion());
    let armed = is_armed();
    let faces = use_swap(&armed, |armed: &bool| *armed);
    let face_rows = faces.rows();
    let press = move |_| {
        if *is_armed.peek() {
            on_revoke.call(());
            return;
        }
        is_armed.set(true);
        restart(timer, move || is_armed.set(false), REVOKE_ARMED_MS);
    };
    let disarm = move |_| {
        stop(timer);
        is_armed.set(false);
    };
    let label = revoke_label_of(armed, &email);
    let classes = revoke_class_of(armed);
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            aria_label: label,
            onclick: press,
            onblur: disarm,
            class: classes,
            AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                span { class: SWAP,
                    for row in face_rows {
                        SwapSlot {
                            key: "{row.key}",
                            class: SWAP_SLOT,
                            presence: row.presence,
                            motion: variants,
                            {revoke_face_of(row.item)}
                        }
                    }
                }
            }
        }
    }
}

/// One invitation, folding open as it joins the list and closing as it
/// leaves.
#[component]
fn InvitationRow(
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_compact: bool,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let should_reduce_motion = use_prefers_reduced_motion();
    let line_variants = label_swap_of(should_reduce_motion());
    let line = line_of(&invitation);
    let lines = use_swap(&line, String::clone);
    let line_rows = lines.rows();
    let email = invitation.email.clone();
    let resend_id = invitation.id.clone();
    let revoke_id = invitation.id.clone();
    let line_swap = cn(&[SWAP, LINE_SWAP]);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex min-h-14 items-center gap-3 py-2 pr-1.5 pl-3",
                PendingAvatar {}
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "truncate text-[13px] leading-tight font-medium", "{email}" }
                    span { class: line_swap,
                        for row in line_rows {
                            SwapSlot {
                                key: "{row.key}",
                                class: SWAP_SLOT,
                                presence: row.presence,
                                motion: line_variants,
                                span { class: "truncate", "{row.item}" }
                            }
                        }
                    }
                }
                if !is_compact {
                    Chip {
                        color: "var(--warning)",
                        class: "hidden sm:inline-flex",
                        ClockIcon { stroke_width: 2.25 }
                        "Pending"
                    }
                }
                div { class: "flex shrink-0 items-center",
                    ResendButton {
                        email: email.clone(),
                        on_resend: move |()| on_resend.call(resend_id.clone()),
                    }
                    RevokeButton {
                        email: email.clone(),
                        on_revoke: move |()| on_revoke.call(revoke_id.clone()),
                    }
                }
            }
        }
    }
}

/// The pending invitations, the way the invite sheet lists them: a dashed
/// avatar slot, the state, resend and a revoke that asks twice.
#[component]
pub fn InvitationList(
    invitations: Vec<Invitation>,
    #[props(default)] is_compact: bool,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_variants_of(should_reduce_motion());
    let rows = use_presence_list(
        &invitations,
        |invitation: &Invitation| invitation.id.clone(),
        PresenceMode::Sync,
    );
    let invitation_rows = rows.rows();
    rsx! {
        ul { class: LIST_SURFACE,
            for row in invitation_rows {
                InvitationRow {
                    key: "{row.key}",
                    invitation: row.item,
                    presence: row.presence,
                    motion,
                    is_compact,
                    on_resend,
                    on_revoke,
                }
            }
        }
    }
}
