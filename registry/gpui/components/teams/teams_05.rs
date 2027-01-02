use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::icons::{CheckIcon, LoaderIcon, PlusIcon, SendIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

fn send_glyph_of(state: SendState) -> AnyElement {
    match state {
        SendState::Idle => SendIcon::new().into_any_element(),
        SendState::Sending => LoaderIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        SendState::Sent => CheckIcon::new().into_any_element(),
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

fn layout_of<T>(items: &[T], key_of: fn(&T) -> String) -> String {
    let keys: Vec<String> = items.iter().map(key_of).collect();
    keys.join("\n")
}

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

fn clear(timer: CopyValue<Option<Timer>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(running) = running {
        running.clear();
    }
}

struct SeatRow {
    key: Key,
    seat: Seat,
    presence: PresenceRow,
    reduce: bool,
}

component!(SeatRow);

impl SeatRow {
    #[track_caller]
    pub fn new(seat: Seat, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            seat,
            presence,
            reduce: false,
        }
    }

    pub fn reduce(mut self, reduce: bool) -> Self {
        self.reduce = reduce;
        self
    }
}

impl RenderOnce for SeatRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            seat,
            presence,
            reduce,
            ..
        } = self;

        let motion = seat_motion_of(&seat, reduce);
        let presence = use_row_presence(window, cx, presence, motion);
        match seat {
            Seat::Invited(invite) => div()
                .look(presence.look())
                .child(
                    Avatar::new()
                        .look(
                            Look::new()
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.3))
                                .size_9()
                                .border_dashed()
                                .bg(transparent_black())
                                .ring_width(px(0.0)),
                        )
                        .seed(invite.email.clone()),
                )
                .child(
                    div()
                        .look(Look::new().sr_only())
                        .child(format!("{}, invited", invite.email)),
                )
                .carried(presence)
                .into_any_element(),
            Seat::Empty(_) => div()
                .look(cn([
                    Look::new()
                        .hairline_border()
                        .border_color(theme().foreground.opacity(0.2))
                        .text_color(theme().muted_foreground.opacity(0.6))
                        .flex()
                        .size_9()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .border_dashed(),
                    presence.look(),
                ]))
                .data("aria-hidden", true)
                .child(PlusIcon::new().look(Look::new().size_3p5()))
                .carried(presence)
                .into_any_element(),
        }
    }
}

struct Seats {
    key: Key,
    invites: Vec<Invite>,
}

component!(Seats);

impl Seats {
    #[track_caller]
    pub fn new(invites: Vec<Invite>) -> Self {
        Self {
            key: Key::here(),
            invites,
        }
    }
}

impl RenderOnce for Seats {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { invites, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let seats = seats_of(&invites);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout_of(&seats, seat_key_of), &SEAT, reduce);
        let list = use_presence_list(window, cx, &seats, seat_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_wrap().gap_2())
            .role(Role::List)
            .aria_label("Seats")
            .children(rows.into_iter().map(|row| {
                SeatRow::new(row.item, row.presence)
                    .key(row.key.clone())
                    .reduce(reduce)
            }))
    }
}

struct ChipRow {
    key: Key,
    invite: Invite,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(ChipRow);

impl ChipRow {
    #[track_caller]
    pub fn new(invite: Invite, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            invite,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ChipRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invite,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let cancel_label = format!("Cancel the invite to {}", invite.email);
        let invite_id = invite.id.clone();
        div()
            .look(cn([
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .h_6()
                    .items_center()
                    .gap_1()
                    .rounded(theme().radius_md)
                    .pl_2()
                    .pr_0p5()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(invite.email.clone())
            .child(
                html::button()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_5()
                            .cursor_pointer()
                            .items_center()
                            .justify_center()
                            .rounded(px(5.0))
                            .hover(|look| {
                                look.text_color(theme().foreground)
                                    .bg(theme().foreground.opacity(0.05))
                            })
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_label(cancel_label)
                    .on_click(move |_| on_remove.call(invite_id.clone()))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
            .carried(presence)
    }
}

struct InviteChips {
    key: Key,
    invites: Vec<Invite>,
    on_remove: EventHandler<String>,
}

component!(InviteChips);

impl InviteChips {
    #[track_caller]
    pub fn new(invites: Vec<Invite>) -> Self {
        Self {
            key: Key::here(),
            invites,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for InviteChips {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invites, on_remove, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = scaled_motion_of(reduce);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout_of(&invites, invite_key_of), &SEAT, reduce);
        let list = use_presence_list(window, cx, &invites, invite_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::List)
            .aria_label("Pending invites")
            .children(rows.into_iter().map(|row| {
                ChipRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .on_remove({
                        let on_remove = on_remove.clone();
                        move |event| on_remove.call(event)
                    })
            }))
    }
}

pub struct Teams05 {
    key: Key,
}

component!(Teams05);
ndekoui_gpui::default_new!(Teams05);

#[allow(dead_code)]
impl Teams05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let draft = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<&'static str>);
        let invites = use_signal(window, cx, Vec::<Invite>::new);
        let send_state = use_signal(window, cx, || SendState::Idle);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let shown_error = use_hook(window, cx, || CopyValue::new(""));
        let label_slide = use_layout_slide(window, cx);
        let state = send_state();
        label_slide.follow(send_key_of(state), &morph_of(reduce), reduce);
        let collapse = row_collapse_of(reduce);
        let current_error = error();
        let has_error = current_error.is_some();
        if let Some(problem) = current_error {
            shown_error.set(problem);
        }
        let last_error = shown_error.cloned();
        let current_invites = invites();
        let has_invites = !current_invites.is_empty();
        let error_presence = use_presence(window, cx, has_error, collapse);
        let chips_presence = use_presence(window, cx, has_invites, collapse);
        let is_sending = state == SendState::Sending;
        let schedule = move |task: Box<dyn FnOnce()>, delay_ms: u64| {
            clear(timer);
            let kept = timer;
            let started = start_timeout(
                {
                    let kept = kept.clone();
                    move || {
                        kept.set(None);
                        task();
                    }
                },
                delay_ms,
            );
            kept.set(Some(started));
        };
        let change_draft = {
            let draft = draft.clone();
            let error = error.clone();
            move |text: String| {
                draft.set(text);
                error.set(None);
            }
        };
        let add_invite = {
            let draft = draft.clone();
            let invites = invites.clone();
            let schedule = schedule.clone();
            let send_state = send_state.clone();
            move |email: String| {
                let invite = Invite {
                    id: email.clone(),
                    email,
                };
                invites.with_mut(|list| list.push(invite));
                draft.set(String::new());
                send_state.set(SendState::Sent);
                schedule(
                    Box::new({
                        let send_state = send_state.clone();
                        move || send_state.set(SendState::Idle)
                    }),
                    SENT_RESET_MS,
                );
            }
        };
        let submit = {
            let draft = draft.clone();
            let invites = invites.clone();
            move |_: FormEvent| {
                prevent_default();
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
                schedule(
                    Box::new({
                        let add_invite = add_invite.clone();
                        move || add_invite(email)
                    }),
                    SEND_DELAY_MS,
                );
            }
        };
        let remove_invite = move |invite_id: String| {
            invites.with_mut(|list| list.retain(|invite| invite.id != invite_id));
        };
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(
                        &[
                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0)),
                        ],
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        TeamTile::new()
                            .name("Design guild")
                            .color("var(--primary)")
                            .size(TileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Design guild"),
                            )
                            .child(
                                SlidingCount::new(invited_label_of)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(current_invites.len()),
                            ),
                    ),
            )
            .child(Seats::new(current_invites.clone()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        "Invite the people who will work here. They join as members once they accept.",
                    ),
            )
            .child(
                control::form(
                    submit,
                    div()
                        .look(Look::new().flex().items_start().gap_2())
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1())
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .value(draft())
                                        .on_value_change(change_draft)
                                        .placeholder("name@example.com")
                                        .aria_label("Email address to invite")
                                        .aria_invalid(has_error),
                                )
                                .when(
                                    error_presence.is_mounted(),
                                    |parent| {
                                        parent
                                            .child(
                                                div()
                                                    .look(
                                                        cn([
                                                            Look::new()
                                                                .text_color(theme().destructive_ink)
                                                                .overflow_hidden()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                            error_presence.look(),
                                                        ]),
                                                    )
                                                    .child(
                                                        div().look(Look::new().block().pt_1p5()).child(last_error),
                                                    )
                                                    .carried(error_presence),
                                            )
                                    },
                                ),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .aria_disabled(is_sending)
                                .child(
                                    Swap::new()
                                        .swap_key(send_key_of(state))
                                        .content({
                                            let state = state.clone();
                                            move || send_glyph_of(state)
                                        }),
                                )
                                .child(div().child(send_label_of(state))),
                        ),
                ),
            )
            .when(
                chips_presence.is_mounted(),
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    cn([
                                        Look::new().mt_neg_4().overflow_hidden(),
                                        chips_presence.look(),
                                    ]),
                                )
                                .child(
                                    div()
                                        .look(Look::new().pt_4())
                                        .child(
                                            InviteChips::new(current_invites).on_remove(remove_invite),
                                        ),
                                )
                                .carried(chips_presence),
                        )
                },
            )
    }
}
