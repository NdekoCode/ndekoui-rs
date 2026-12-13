use leptos::prelude::*;
use ndekoui_leptos::effect::{Timer, start_timeout};
use ndekoui_leptos::icons::{CheckIcon, LoaderIcon, PlusIcon, SendIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::parts::collapse::row_collapse_of;
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;
use super::parts::team_tile::{TeamTile, TileSize};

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

fn send_key_of(state: SendState) -> String {
    let key = match state {
        SendState::Sending => "sending",
        SendState::Sent => "sent",
        SendState::Idle => "idle",
    };
    key.to_string()
}

fn send_glyph_of(state: SendState) -> AnyView {
    match state {
        SendState::Idle => view! { <SendIcon /> }.into_any(),
        SendState::Sending => view! { <LoaderIcon class="animate-spin" /> }.into_any(),
        SendState::Sent => view! { <CheckIcon /> }.into_any(),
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

/// A list that slides its rows to their new places: `drawn` follows
/// `items` once the rows are measured where they stand.
fn follow_with_slide<T>(
    items: Signal<Vec<T>>,
    slide: LayoutSlide,
    reduce: Signal<bool>,
) -> RwSignal<Vec<T>>
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let drawn = RwSignal::new(items.get_untracked());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let next = items.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        slide.slide_on_change(SEAT, reduce.get_untracked());
        drawn.set(next);
    });
    drawn
}

/// One seat, entering, at rest or leaving.
#[component]
fn SeatRow(seat: Seat, presence: PresenceRow, reduce: Signal<bool>) -> impl IntoView {
    let row_motion = seat.clone();
    let motion = Signal::derive(move || seat_motion_of(&row_motion, reduce.get()));
    let presence = use_row_presence(presence, motion);
    match seat {
        Seat::Invited(invite) => {
            let label = format!("{}, invited", invite.email);
            view! {
                <li style=move || presence.style() node_ref=presence.node()>
                    <Avatar
                        class="hairline-border border-foreground/30 size-9 border-dashed bg-transparent ring-0"
                        seed=invite.email
                    />
                    <span class="sr-only">{label}</span>
                </li>
            }
            .into_any()
        }
        Seat::Empty(_) => view! {
            <li
                aria-hidden="true"
                class="hairline-border border-foreground/20 text-muted-foreground/60 flex size-9 items-center justify-center rounded-full border-dashed"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <PlusIcon class="size-3.5" />
            </li>
        }
        .into_any(),
    }
}

/// The seats of the team, filled with each address invited.
#[component]
fn Seats(#[prop(into)] invites: Signal<Vec<Invite>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let seats = Signal::derive(move || invites.with(|list| seats_of(list)));
    let drawn = follow_with_slide(seats, slide, should_reduce_motion);
    let rows = use_presence_list(drawn, seat_key_of, PresenceMode::PopLayout);
    view! {
        <ul aria-label="Seats" class="flex flex-wrap gap-2" node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <SeatRow seat=row.item presence=row.presence reduce=should_reduce_motion />
            </For>
        </ul>
    }
}

/// One pending invite, with a way to cancel it.
#[component]
fn ChipRow(
    invite: Invite,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let cancel_label = format!("Cancel the invite to {}", invite.email);
    let invite_id = invite.id.clone();
    view! {
        <li
            class="bg-foreground/[0.05] inline-flex h-6 items-center gap-1 rounded-md ps-2 pe-0.5 text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {invite.email}
            <button
                type="button"
                aria-label=cancel_label
                on:click=move |_| on_remove.run(invite_id.clone())
                class="text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 inline-flex size-5 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]"
            >
                <XIcon class="size-3" />
            </button>
        </li>
    }
}

/// The pending invites as chips.
#[component]
fn InviteChips(
    #[prop(into)] invites: Signal<Vec<Invite>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || scaled_motion_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = follow_with_slide(invites, slide, should_reduce_motion);
    let rows = use_presence_list(drawn, invite_key_of, PresenceMode::PopLayout);
    view! {
        <ul aria-label="Pending invites" class="flex flex-wrap gap-1.5" node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <ChipRow invite=row.item presence=row.presence motion=motion on_remove=on_remove />
            </For>
        </ul>
    }
}

/// A team with dashed seats that fill with each address invited, the
/// Invite button going through Sending to Sent.
#[component]
pub fn Teams05() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title_id = use_id();
    let error_id = use_id();
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<&'static str>);
    let invites = RwSignal::new(Vec::<Invite>::new());
    let send_state = RwSignal::new(SendState::Idle);
    let timer = StoredValue::new(None::<Timer>);
    let label_slide = use_layout_slide();
    let collapse = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let has_invites = Signal::derive(move || invites.with(|list| !list.is_empty()));
    let error_presence = use_presence(has_error, collapse);
    let chips_presence = use_presence(has_invites, collapse);
    // The last problem stays written while its line closes.
    let shown_error = Memo::new(move |previous: Option<&&'static str>| {
        let fallback = previous.copied().unwrap_or_default();
        error.get().unwrap_or(fallback)
    });
    let invited_count = Signal::derive(move || invites.with(Vec::len));
    on_cleanup(move || {
        let running = timer.get_value();
        if let Some(running) = running {
            running.clear();
        }
    });
    let schedule = move |task: Box<dyn FnOnce()>, delay_ms: u64| {
        let running = timer.get_value();
        if let Some(running) = running {
            running.clear();
        }
        let started = start_timeout(
            move || {
                timer.set_value(None);
                task();
            },
            delay_ms,
        );
        timer.set_value(Some(started));
    };
    // The label slides to its new place as the glyph beside it changes.
    let move_to = move |next: SendState| {
        let reduce = should_reduce_motion.get_untracked();
        label_slide.slide_on_change(morph_of(reduce), reduce);
        send_state.set(next);
    };
    let change_draft = move |text: String| {
        draft.set(text);
        error.set(None);
    };
    let add_invite = move |email: String| {
        let invite = Invite {
            id: email.clone(),
            email,
        };
        invites.update(|list| list.push(invite));
        draft.set(String::new());
        move_to(SendState::Sent);
        schedule(Box::new(move || move_to(SendState::Idle)), SENT_RESET_MS);
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let is_sending = send_state.get_untracked() == SendState::Sending;
        if is_sending {
            return;
        }
        let typed = draft.get_untracked();
        let email = typed.trim().to_string();
        let problem = invites.with_untracked(|list| error_of(&email, list));
        if problem.is_some() {
            error.set(problem);
            return;
        }
        move_to(SendState::Sending);
        schedule(Box::new(move || add_invite(email)), SEND_DELAY_MS);
    };
    let remove_invite = Callback::new(move |invite_id: String| {
        invites.update(|list| list.retain(|invite| invite.id != invite_id));
    });
    let swap_key = Signal::derive(move || send_key_of(send_state.get()));
    let is_sending = move || (send_state.get() == SendState::Sending).to_string();
    let value = Signal::derive(move || draft.get());
    let labelled_by = title_id.clone();
    let described_by = error_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex w-full max-w-[26rem] flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-center gap-3">
                <TeamTile name="Design guild" color="var(--primary)" size=TileSize::Lg />
                <div class="min-w-0">
                    <h3 id=title_id class="text-sm font-medium">
                        "Design guild"
                    </h3>
                    <SlidingCount
                        value=invited_count
                        format=invited_label_of
                        class="text-muted-foreground text-xs"
                    />
                </div>
            </div>
            <Seats invites=invites />
            <p class="text-muted-foreground text-[13px] leading-5">
                "Invite the people who will work here. They join as members once they accept."
            </p>
            <form novalidate=true on:submit=submit class="flex items-start gap-2">
                <div class="min-w-0 flex-1">
                    <Input
                        attr:r#type="email"
                        value=value
                        on_value_change=change_draft
                        attr:placeholder="name@example.com"
                        attr:aria-label="Email address to invite"
                        attr:aria-invalid=move || has_error.get().to_string()
                        aria_describedby=described_by
                    />
                    <Show when=move || error_presence.is_mounted()>
                        <p
                            id=error_id.clone()
                            class="text-destructive-ink overflow-hidden text-xs"
                            style=move || error_presence.style()
                            node_ref=error_presence.node()
                        >
                            <span class="block pt-1.5">{move || shown_error.get()}</span>
                        </p>
                    </Show>
                </div>
                <Button r#type="submit" attr:aria-disabled=is_sending>
                    <Swap swap_key=swap_key>{move || send_glyph_of(send_state.get())}</Swap>
                    <span node_ref=label_slide.item()>{move || send_label_of(send_state.get())}</span>
                </Button>
            </form>
            <Show when=move || chips_presence.is_mounted()>
                <div
                    class="-mt-4 overflow-hidden"
                    style=move || chips_presence.style()
                    node_ref=chips_presence.node()
                >
                    <div class="pt-4">
                        <InviteChips invites=invites on_remove=remove_invite />
                    </div>
                </div>
            </Show>
        </section>
    }
}
