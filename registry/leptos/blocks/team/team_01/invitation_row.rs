//! A pending invitation: not a member yet, so its outline and its avatar
//! slot are dashed.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::Timer;
use ndekoui_leptos::icons::{
    CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon,
};
use ndekoui_leptos::motion::{PresenceMotion, use_swap};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn resend_glyph_of(state: ResendState) -> AnyView {
    match state {
        ResendState::Sending => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        ResendState::Sent => view! { <CheckIcon class="text-success-foreground" /> }.into_any(),
        ResendState::Idle => view! { <SendIcon /> }.into_any(),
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
    #[prop(into)] text: Signal<String>,
    motion: Signal<PresenceMotion>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let texts = use_swap(text, String::clone);
    let classes = cn(&[SWAP, class]);
    view! {
        <span class=classes>
            <For each=move || texts.rows() key=|row| row.key.clone() let:row>
                <SwapSlot class=SWAP_SLOT presence=row.presence motion=motion>
                    {row.item}
                </SwapSlot>
            </For>
        </span>
    }
}

/// Someone invited who has not joined: an empty dashed slot with an
/// envelope and a clock.
#[component]
fn PendingAvatar() -> impl IntoView {
    view! {
        <span aria-hidden="true" class="relative inline-flex shrink-0">
            <span class="hairline-border border-foreground/25 text-muted-foreground flex size-9 items-center justify-center rounded-full border-dashed">
                <MailIcon class="size-4" />
            </span>
            <span class="bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px">
                <span class="chip-3d flex size-4 items-center justify-center rounded-full [--chip:var(--warning)]">
                    <ClockIcon class="size-2.5" stroke_width=2.75 />
                </span>
            </span>
        </span>
    }
}

/// Sends the invitation again: the glyph goes from the plane to a spinner
/// to a check while the label follows, then both come back.
#[component]
fn ResendButton(email: String, on_resend: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = RwSignal::new(ResendState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let icon_variants = Signal::derive(move || icon_swap_of(should_reduce_motion.get()));
    let label_variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let label = Signal::derive(move || {
        let label = resend_label_of(state.get());
        label.to_string()
    });
    let glyphs = use_swap(state, resend_key_of);
    on_cleanup(move || stop(timer));
    let resend = move |_: ev::MouseEvent| {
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
    let aria_label = format!("Send the invitation to {email} again");
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            attr:aria-label=aria_label
            attr:aria-busy=busy
            on_click=resend
        >
            <span class=SWAP>
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <SwapSlot class=SWAP_SLOT presence=row.presence motion=icon_variants>
                        {resend_glyph_of(row.item)}
                    </SwapSlot>
                </For>
            </span>
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                <TextSwap text=label motion=label_variants />
            </AnimatedSize>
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
    let label_variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let label = Signal::derive(move || {
        let label = revoke_label_of(is_armed.get());
        label.to_string()
    });
    on_cleanup(move || stop(timer));
    let press = move |_: ev::MouseEvent| {
        if is_armed.get_untracked() {
            on_revoke.run(());
            return;
        }
        is_armed.set(true);
        restart(timer, move || is_armed.set(false), REVOKE_ARMED_MS);
    };
    let disarm = move |_: ev::FocusEvent| {
        stop(timer);
        is_armed.set(false);
    };
    let aria_label = move || revoke_aria_label_of(is_armed.get(), &email);
    let classes = Signal::derive(move || revoke_class_of(is_armed.get()));
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            attr:aria-label=aria_label
            on_click=press
            on:blur=disarm
            class=classes
        >
            <TrashIcon />
            <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                <TextSwap text=label motion=label_variants />
            </AnimatedSize>
        </Button>
    }
}

/// A pending invitation: not a member yet, so its outline and its avatar
/// slot are dashed.
#[component]
pub fn InvitationRow(
    #[prop(into)] invitation: Signal<Invitation>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let first = invitation.get_untracked();
    let email = first.email;
    let invitation_id = first.id;
    let role_label = role_label_of(first.role);
    let role_line = format!("Invited as {role_label}");
    let sent_label = Signal::derive(move || {
        let label = invitation.with(|current| current.sent_label);
        label.to_string()
    });
    let resend_id = invitation_id.clone();
    let resend = Callback::new(move |()| on_resend.run(resend_id.clone()));
    let revoke = Callback::new(move |()| on_revoke.run(invitation_id.clone()));
    let row_class = cn(&[MEMBER_GRID, MEMBER_CARD_HEIGHT, ROW_OUTLINE]);
    view! {
        <div class=row_class>
            <div class="col-span-3 flex min-w-0 items-center gap-3 px-4 py-3 xl:col-span-1">
                <PendingAvatar />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="truncate text-[13px] font-medium">{email.clone()}</p>
                    <p class="text-muted-foreground truncate text-xs">{role_line}</p>
                </div>
            </div>
            <div class="xl:hairline-l border-foreground/20 col-span-3 flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 border-dashed px-4 pb-3 xl:col-span-5 xl:py-3">
                <Chip color="var(--warning)">
                    <ClockIcon stroke_width=2.25 />
                    "Pending"
                </Chip>
                <TextSwap
                    text=sent_label
                    motion=label_variants
                    class="text-muted-foreground text-xs"
                />
                <div class="ml-auto flex items-center gap-1">
                    <ResendButton email=email.clone() on_resend=resend />
                    <RevokeButton email=email on_revoke=revoke />
                </div>
            </div>
        </div>
    }
}
