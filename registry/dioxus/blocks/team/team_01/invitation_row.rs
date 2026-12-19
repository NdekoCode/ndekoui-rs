//! A pending invitation: not a member yet, so its outline and its avatar
//! slot are dashed.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::Timer;
use ndekoui_dioxus::icons::{
    CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon,
};
use ndekoui_dioxus::motion::{PresenceMotion, use_swap};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::data::{Invitation, role_label_of};
use super::member_parts::{
    MEMBER_CARD_HEIGHT, MEMBER_GRID, SwapSlot, icon_swap_of, label_swap_of, restart, stop,
};

/// Where a resend stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResendState {
    Idle,
    Sending,
    Sent,
}

const SENDING_MS: u64 = 700;

const SENT_MS: u64 = 1400;

const REVOKE_ARMED_MS: u64 = 4000;

const SWAP: &str = "relative inline-flex items-center";

const SWAP_SLOT: &str = "inline-flex items-center whitespace-nowrap";

const REVOKE: &str = "hover:text-destructive-ink";

const REVOKE_ARMED: &str = "bg-destructive/10 text-destructive-ink";

const ROW_OUTLINE: &str = "hairline-border border-foreground/20 rounded-xl border-dashed";

fn resend_label_of(state: ResendState) -> &'static str {
    if state == ResendState::Sending {
        return "Sending";
    }
    if state == ResendState::Sent {
        return "Sent";
    }
    "Resend"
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

fn revoke_label_of(is_armed: bool) -> &'static str {
    if is_armed {
        return "Revoke now";
    }
    "Revoke"
}

fn revoke_aria_label_of(is_armed: bool, email: &str) -> String {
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

/// A label that swaps for the next one: the old one leaves where it stood
/// while the new one comes in.
#[component]
fn TextSwap(
    text: &'static str,
    motion: PresenceMotion,
    #[props(default)] class: &'static str,
) -> Element {
    let texts = use_swap(&text, |text: &&'static str| *text);
    let text_rows = texts.rows();
    let classes = cn(&[SWAP, class]);
    rsx! {
        span { class: classes,
            for row in text_rows {
                SwapSlot {
                    key: "{row.key}",
                    class: SWAP_SLOT,
                    presence: row.presence,
                    motion,
                    "{row.item}"
                }
            }
        }
    }
}

/// Someone invited who has not joined: an empty dashed slot with an
/// envelope and a clock.
#[component]
fn PendingAvatar() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "relative inline-flex shrink-0",
            span { class: "hairline-border border-foreground/25 text-muted-foreground flex size-9 items-center justify-center rounded-full border-dashed",
                MailIcon { class: "size-4" }
            }
            span { class: "bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px",
                span { class: "chip-3d flex size-4 items-center justify-center rounded-full [--chip:var(--warning)]",
                    ClockIcon { class: "size-2.5", stroke_width: 2.75 }
                }
            }
        }
    }
}

/// Sends the invitation again: the glyph goes from the plane to a spinner
/// to a check while the label follows, then both come back.
#[component]
fn ResendButton(email: String, on_resend: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut state = use_signal(|| ResendState::Idle);
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    let icon_variants = icon_swap_of(should_reduce_motion());
    let label_variants = label_swap_of(should_reduce_motion());
    let current = state();
    let glyphs = use_swap(&current, resend_key_of);
    let glyph_rows = glyphs.rows();
    let label = resend_label_of(current);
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
    let aria_label = format!("Send the invitation to {email} again");
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            aria_label,
            aria_busy: "{is_sending}",
            onclick: resend,
            span { class: SWAP,
                for row in glyph_rows {
                    SwapSlot {
                        key: "{row.key}",
                        class: SWAP_SLOT,
                        presence: row.presence,
                        motion: icon_variants,
                        {resend_glyph_of(row.item)}
                    }
                }
            }
            AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                TextSwap { text: label, motion: label_variants }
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
    let label_variants = label_swap_of(should_reduce_motion());
    let armed = is_armed();
    let label = revoke_label_of(armed);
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
    let aria_label = revoke_aria_label_of(armed, &email);
    let classes = revoke_class_of(armed);
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            aria_label,
            onclick: press,
            onblur: disarm,
            class: classes,
            TrashIcon {}
            AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                TextSwap { text: label, motion: label_variants }
            }
        }
    }
}

/// A pending invitation: not a member yet, so its outline and its avatar
/// slot are dashed.
#[component]
pub fn InvitationRow(
    invitation: Invitation,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_swap_of(should_reduce_motion());
    let role_label = role_label_of(invitation.role);
    let role_line = format!("Invited as {role_label}");
    let sent_label = invitation.sent_label;
    let resend_id = invitation.id.clone();
    let revoke_id = invitation.id.clone();
    let resend = move |()| on_resend.call(resend_id.clone());
    let revoke = move |()| on_revoke.call(revoke_id.clone());
    let row_class = cn(&[MEMBER_GRID, MEMBER_CARD_HEIGHT, ROW_OUTLINE]);
    let email = invitation.email;
    rsx! {
        div { class: row_class,
            div { class: "col-span-3 flex min-w-0 items-center gap-3 px-4 py-3 xl:col-span-1",
                PendingAvatar {}
                div { class: "flex min-w-0 flex-col gap-0.5",
                    p { class: "truncate text-[13px] font-medium", "{email}" }
                    p { class: "text-muted-foreground truncate text-xs", "{role_line}" }
                }
            }
            div { class: "xl:hairline-l border-foreground/20 col-span-3 flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 border-dashed px-4 pb-3 xl:col-span-5 xl:py-3",
                Chip { color: "var(--warning)",
                    ClockIcon { stroke_width: 2.25 }
                    "Pending"
                }
                TextSwap {
                    text: sent_label,
                    motion: label_variants,
                    class: "text-muted-foreground text-xs",
                }
                div { class: "ml-auto flex items-center gap-1",
                    ResendButton { email: email.clone(), on_resend: resend }
                    RevokeButton { email, on_revoke: revoke }
                }
            }
        }
    }
}
