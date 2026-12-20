use dioxus::prelude::*;
use ndekoui_dioxus::effect::{Timer, start_timeout};
use ndekoui_dioxus::icons::{CheckIcon, LoaderIcon, PlusIcon, SendIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::avatar::Avatar;
use crate::components::button::Button;
use crate::components::input::Input;

use self::parts::collapse::row_collapse_of;
use self::parts::sliding_count::SlidingCount;
use self::parts::swap::Swap;
use self::parts::team_tile::{TeamTile, TileSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SendState {
    Idle,
    Sending,
    Sent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Invite {
    id: String,
    email: String,
}

/// A seat of the team: someone invited, or an empty one.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Seat {
    Invited(Invite),
    Empty(usize),
}

const MIN_SLOTS: usize = 4;
const SEND_DELAY_MS: u64 = 650;
const SENT_RESET_MS: u64 = 1400;

const MORPH: Transition = Transition::spring(0.3, 0.0);
const SEAT: Transition = Transition::tween(0.2, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SEAT,
    delay: 0.0,
    exit_transition: SEAT,
    exit_delay: 0.0,
};

fn morph_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MORPH
}

fn seat_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.85
}

fn scaled_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(seat_scale_of(should_reduce_motion)),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: SHOWN,
        exit: hidden,
        transition: SEAT,
        delay: 0.0,
        exit_transition: SEAT,
        exit_delay: 0.0,
    }
}

fn seat_motion_of(seat: &Seat, should_reduce_motion: bool) -> PresenceMotion {
    if let Seat::Empty(_) = seat {
        return FADE_VARIANTS;
    }
    scaled_motion_of(should_reduce_motion)
}

fn send_label_of(state: SendState) -> &'static str {
    match state {
        SendState::Sending => "Sending",
        SendState::Sent => "Sent",
        SendState::Idle => "Invite",
    }
}

fn send_key_of(state: SendState) -> &'static str {
    match state {
        SendState::Sending => "sending",
        SendState::Sent => "sent",
        SendState::Idle => "idle",
    }
}

fn send_glyph_of(state: SendState) -> Element {
    match state {
        SendState::Idle => rsx! {
            SendIcon {}
        },
        SendState::Sending => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        SendState::Sent => rsx! {
            CheckIcon {}
        },
    }
}

fn invited_label_of(count: usize) -> String {
    if count == 0 {
        return "No members yet".to_string();
    }
    if count == 1 {
        return "1 invited, waiting to join".to_string();
    }
    format!("{count} invited, waiting to join")
}

fn empty_slot_count_of(invited_count: usize) -> usize {
    let missing = MIN_SLOTS.saturating_sub(invited_count);
    missing.max(1)
}

fn seats_of(invites: &[Invite]) -> Vec<Seat> {
    let invited = invites.iter().cloned().map(Seat::Invited);
    let empty_count = empty_slot_count_of(invites.len());
    let empty = (0..empty_count).map(Seat::Empty);
    invited.chain(empty).collect()
}

fn seat_key_of(seat: &Seat) -> String {
    match seat {
        Seat::Invited(invite) => invite.id.clone(),
        Seat::Empty(slot) => format!("empty-{slot}"),
    }
}

fn invite_key_of(invite: &Invite) -> String {
    invite.id.clone()
}

/// The keys of a list in order, so a slide sees when the list changes.
fn layout_of<T>(items: &[T], key_of: fn(&T) -> String) -> String {
    let keys: Vec<String> = items.iter().map(key_of).collect();
    keys.join("\n")
}

/// An address as `name@example.com` reads: something, an at sign, a
/// domain with a dot, and no spaces.
fn is_email(email: &str) -> bool {
    let has_space = email.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    let Some((name, ending)) = domain.rsplit_once('.') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_ending = !ending.is_empty();
    has_name && has_ending
}

fn error_of(email: &str, invites: &[Invite]) -> Option<&'static str> {
    if !is_email(email) {
        return Some("Enter an address like name@example.com");
    }
    let is_already_invited = invites.iter().any(|invite| invite.email == email);
    if is_already_invited {
        return Some("This address is already invited");
    }
    None
}

fn clear(mut timer: CopyValue<Option<Timer>>) {
    let running = timer.take();
    if let Some(running) = running {
        running.clear();
    }
}

/// One seat, entering, at rest or leaving.
#[component]
fn SeatRow(seat: Seat, presence: PresenceRow, reduce: bool) -> Element {
    let motion = seat_motion_of(&seat, reduce);
    let presence = use_row_presence(presence, motion);
    match seat {
        Seat::Invited(invite) => rsx! {
            li {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                Avatar {
                    class: "hairline-border border-foreground/30 size-9 border-dashed bg-transparent ring-0",
                    seed: invite.email.clone(),
                }
                span { class: "sr-only", "{invite.email}, invited" }
            }
        },
        Seat::Empty(_) => rsx! {
            li {
                aria_hidden: "true",
                class: "hairline-border border-foreground/20 text-muted-foreground/60 flex size-9 items-center justify-center rounded-full border-dashed",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                PlusIcon { class: "size-3.5" }
            }
        },
    }
}

/// The seats of the team, filled with each address invited.
#[component]
fn Seats(invites: Vec<Invite>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let seats = seats_of(&invites);
    let slide = use_layout_slide();
    // Measures the seats before the list below changes the page.
    slide.follow(&layout_of(&seats, seat_key_of), &SEAT, reduce);
    let list = use_presence_list(&seats, seat_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        ul {
            aria_label: "Seats",
            class: "flex flex-wrap gap-2",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                SeatRow {
                    key: "{row.key}",
                    seat: row.item,
                    presence: row.presence,
                    reduce,
                }
            }
        }
    }
}

/// One pending invite, with a way to cancel it.
#[component]
fn ChipRow(
    invite: Invite,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let cancel_label = format!("Cancel the invite to {}", invite.email);
    let invite_id = invite.id.clone();
    rsx! {
        li {
            class: "bg-foreground/[0.05] inline-flex h-6 items-center gap-1 rounded-md ps-2 pe-0.5 text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{invite.email}"
            button {
                r#type: "button",
                aria_label: cancel_label,
                onclick: move |_| on_remove.call(invite_id.clone()),
                class: "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 inline-flex size-5 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]",
                XIcon { class: "size-3" }
            }
        }
    }
}

/// The pending invites as chips.
#[component]
fn InviteChips(invites: Vec<Invite>, on_remove: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = scaled_motion_of(reduce);
    let slide = use_layout_slide();
    // Measures the chips before the list below changes the page.
    slide.follow(&layout_of(&invites, invite_key_of), &SEAT, reduce);
    let list = use_presence_list(&invites, invite_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        ul {
            aria_label: "Pending invites",
            class: "flex flex-wrap gap-1.5",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                ChipRow {
                    key: "{row.key}",
                    invite: row.item,
                    presence: row.presence,
                    motion,
                    on_remove,
                }
            }
        }
    }
}

/// A team with dashed seats that fill with each address invited, the
/// Invite button going through Sending to Sent.
#[component]
pub fn Teams05() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let title_id = use_id();
    let error_id = use_id();
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<&'static str>);
    let mut invites = use_signal(Vec::<Invite>::new);
    let mut send_state = use_signal(|| SendState::Idle);
    let timer = use_hook(|| CopyValue::new(None::<Timer>));
    let mut shown_error = use_hook(|| CopyValue::new(""));
    let label_slide = use_layout_slide();
    let state = send_state();
    // The label slides to its new place as the glyph beside it changes.
    label_slide.follow(send_key_of(state), &morph_of(reduce), reduce);
    let collapse = row_collapse_of(reduce);
    let current_error = error();
    let has_error = current_error.is_some();
    // The last problem stays written while its line closes.
    if let Some(problem) = current_error {
        shown_error.set(problem);
    }
    let last_error = shown_error.cloned();
    let current_invites = invites();
    let has_invites = !current_invites.is_empty();
    let error_presence = use_presence(has_error, collapse);
    let chips_presence = use_presence(has_invites, collapse);
    let is_sending = state == SendState::Sending;
    let schedule = move |task: Box<dyn FnOnce()>, delay_ms: u64| {
        clear(timer);
        let mut kept = timer;
        let started = start_timeout(
            move || {
                kept.set(None);
                task();
            },
            delay_ms,
        );
        kept.set(Some(started));
    };
    let change_draft = move |text: String| {
        draft.set(text);
        error.set(None);
    };
    let mut add_invite = move |email: String| {
        let invite = Invite {
            id: email.clone(),
            email,
        };
        invites.with_mut(|list| list.push(invite));
        draft.set(String::new());
        send_state.set(SendState::Sent);
        schedule(
            Box::new(move || send_state.set(SendState::Idle)),
            SENT_RESET_MS,
        );
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let is_busy = *send_state.peek() == SendState::Sending;
        if is_busy {
            return;
        }
        let typed = draft.peek().clone();
        let email = typed.trim().to_string();
        let problem = error_of(&email, &invites.peek());
        if problem.is_some() {
            error.set(problem);
            return;
        }
        send_state.set(SendState::Sending);
        schedule(Box::new(move || add_invite(email)), SEND_DELAY_MS);
    };
    let remove_invite = move |invite_id: String| {
        invites.with_mut(|list| list.retain(|invite| invite.id != invite_id));
    };
    rsx! {
        section {
            aria_labelledby: title_id.clone(),
            class: "bg-card hairline-ring ring-border flex w-full max-w-[26rem] flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center gap-3",
                TeamTile {
                    name: "Design guild",
                    color: "var(--primary)",
                    size: TileSize::Lg,
                }
                div { class: "min-w-0",
                    h3 { id: title_id, class: "text-sm font-medium", "Design guild" }
                    SlidingCount {
                        value: current_invites.len(),
                        format: invited_label_of,
                        class: "text-muted-foreground text-xs",
                    }
                }
            }
            Seats { invites: current_invites.clone() }
            p { class: "text-muted-foreground text-[13px] leading-5",
                "Invite the people who will work here. They join as members once they accept."
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex items-start gap-2",
                div { class: "min-w-0 flex-1",
                    Input {
                        r#type: "email",
                        value: "{draft()}",
                        on_value_change: change_draft,
                        placeholder: "name@example.com",
                        aria_label: "Email address to invite",
                        aria_invalid: "{has_error}",
                        aria_describedby: error_id.clone(),
                    }
                    if error_presence.is_mounted() {
                        p {
                            id: error_id,
                            class: "text-destructive-ink overflow-hidden text-xs",
                            style: error_presence.style(),
                            "data-ndekoui-presence": error_presence.mark(),
                            onmounted: move |event| error_presence.on_mounted(event),
                            span { class: "block pt-1.5", "{last_error}" }
                        }
                    }
                }
                Button { r#type: "submit", aria_disabled: "{is_sending}",
                    Swap { swap_key: send_key_of(state), {send_glyph_of(state)} }
                    span {
                        "data-ndekoui-slide-item": label_slide.mark(),
                        onmounted: move |event| label_slide.on_mounted(event),
                        "{send_label_of(state)}"
                    }
                }
            }
            if chips_presence.is_mounted() {
                div {
                    class: "-mt-4 overflow-hidden",
                    style: chips_presence.style(),
                    "data-ndekoui-presence": chips_presence.mark(),
                    onmounted: move |event| chips_presence.on_mounted(event),
                    div { class: "pt-4",
                        InviteChips {
                            invites: current_invites,
                            on_remove: remove_invite,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
