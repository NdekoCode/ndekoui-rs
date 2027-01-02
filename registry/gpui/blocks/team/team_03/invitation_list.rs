use gpui::Role;
use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::data::{Invitation, role_label_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResendState {
    Idle,
    Sending,
    Sent,
}

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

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

pub fn list_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .py_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn swap_look() -> Look {
    Look::new().relative().flex().items_center()
}

fn swap_slot_look() -> Look {
    Look::new()
        .flex()
        .max_w_full()
        .min_w_0()
        .items_center()
        .whitespace_nowrap()
}

fn line_swap_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_w_0()
        .text_xs()
        .line_height(relative(1.25))
}

fn revoke_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .min_w_7()
        .px_1p5()
        .hover(|look| look.text_color(theme().destructive_ink))
}

fn revoke_armed_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
}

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

pub fn stop(timer: CopyValue<Option<Timer>>) {
    let running = std::mem::take(&mut *timer.write());
    if let Some(running) = running {
        running.clear();
    }
}

pub fn restart(timer: CopyValue<Option<Timer>>, task: impl FnOnce() + 'static, delay_ms: u64) {
    stop(timer);
    let started = start_timeout(
        {
            let timer = timer.clone();
            move || {
                timer.set(None);
                task();
            }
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

fn resend_glyph_of(state: ResendState) -> AnyElement {
    match state {
        ResendState::Sending => LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element(),
        ResendState::Sent => CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground))
            .into_any_element(),
        ResendState::Idle => SendIcon::new().into_any_element(),
    }
}

fn revoke_face_of(is_armed: bool) -> AnyElement {
    if is_armed {
        return "Revoke".into_any_element();
    }
    TrashIcon::new().into_any_element()
}

fn revoke_label_of(is_armed: bool, email: &str) -> String {
    if is_armed {
        return format!("Confirm: revoke the invitation sent to {email}");
    }
    format!("Revoke the invitation sent to {email}")
}

fn revoke_look_of(is_armed: bool) -> Look {
    if is_armed {
        return cn([revoke_look(), revoke_armed_look()]);
    }
    revoke_look()
}

fn line_of(invitation: &Invitation) -> String {
    let role_label = role_label_of(invitation.role);
    let invited_by = invitation.invited_by;
    let sent_label = invitation.sent_label;
    format!("{role_label} · Invited by {invited_by} · {sent_label}")
}

pub struct SwapSlot {
    key: Key,
    look: Look,
    presence: PresenceRow,
    motion: PresenceMotion,
    children: Vec<AnyElement>,
}

component!(SwapSlot);

#[allow(dead_code)]
impl SwapSlot {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            presence,
            motion,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SwapSlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SwapSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            presence,
            motion,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .children(children)
            .carried(presence)
    }
}

struct PendingAvatar {
    key: Key,
}

component!(PendingAvatar);

impl PendingAvatar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PendingAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_border()
                            .border_color(theme().foreground.opacity(0.25))
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_8()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border_dashed(),
                    )
                    .child(MailIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .absolute()
                            .right_neg_0p5()
                            .bottom_neg_0p5()
                            .flex()
                            .rounded_full()
                            .p_px(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .chip_3d(theme().warning)
                                    .flex()
                                    .size_3p5()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            )
                            .child(
                                ClockIcon::new()
                                    .look(Look::new().size_2())
                                    .stroke_width(2.75),
                            ),
                    ),
            )
    }
}

struct ResendButton {
    key: Key,
    email: String,
    on_resend: EventHandler<()>,
}

component!(ResendButton);

impl ResendButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            on_resend: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(()) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }
}

impl RenderOnce for ResendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email, on_resend, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = use_signal(window, cx, || ResendState::Idle);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let variants = icon_swap_of(should_reduce_motion());
        let current = state();
        let glyphs = use_swap(window, cx, &current, resend_key_of);
        let glyph_rows = glyphs.rows();
        let resend = move |_| {
            let is_idle = *state.peek() == ResendState::Idle;
            if !is_idle {
                return;
            }
            state.set(ResendState::Sending);
            restart(
                timer,
                {
                    let on_resend = on_resend.clone();
                    let state = state.clone();
                    let timer = timer.clone();
                    move || {
                        on_resend.call(());
                        state.set(ResendState::Sent);
                        restart(
                            timer,
                            {
                                let state = state.clone();
                                move || state.set(ResendState::Idle)
                            },
                            SENT_MS,
                        );
                    }
                },
                SENDING_MS,
            );
        };
        let is_sending = current == ResendState::Sending;
        let label = format!("Send the invitation to {email} again");
        Button::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .hover(|look| look.text_color(theme().foreground)),
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(label)
            .aria_busy(is_sending)
            .title("Send again")
            .on_click(resend)
            .child(
                div()
                    .look(swap_look())
                    .children(glyph_rows.into_iter().map(|row| {
                        SwapSlot::new(row.presence, variants)
                            .key(row.key)
                            .look(swap_slot_look())
                            .child(resend_glyph_of(row.item))
                    })),
            )
    }
}

struct RevokeButton {
    key: Key,
    email: String,
    on_revoke: EventHandler<()>,
}

component!(RevokeButton);

impl RevokeButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(()) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for RevokeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email, on_revoke, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_armed = use_signal(window, cx, || false);
        let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
        let variants = label_swap_of(should_reduce_motion());
        let armed = is_armed();
        let faces = use_swap(window, cx, &armed, |armed: &bool| *armed);
        let face_rows = faces.rows();
        let press = {
            let is_armed = is_armed.clone();
            let timer = timer.clone();
            move |_| {
                if *is_armed.peek() {
                    on_revoke.call(());
                    return;
                }
                is_armed.set(true);
                restart(
                    timer,
                    {
                        let is_armed = is_armed.clone();
                        move || is_armed.set(false)
                    },
                    REVOKE_ARMED_MS,
                );
            }
        };
        let disarm = move |_| {
            stop(timer);
            is_armed.set(false);
        };
        let label = revoke_label_of(armed, &email);
        let looks = revoke_look_of(armed);
        Button::new()
            .look(looks)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .aria_label(label)
            .on_click(press)
            .on_blur(disarm)
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(
                        div()
                            .look(swap_look())
                            .children(face_rows.into_iter().map(|row| {
                                SwapSlot::new(row.presence, variants)
                                    .key(row.key.to_string())
                                    .look(swap_slot_look())
                                    .child(revoke_face_of(row.item))
                            })),
                    ),
            )
    }
}

struct InvitationRow {
    key: Key,
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_compact: bool,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationRow);

impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            invitation,
            presence,
            motion,
            is_compact: false,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn is_compact(mut self, is_compact: bool) -> Self {
        self.is_compact = is_compact;
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitation,
            presence,
            motion,
            is_compact,
            on_resend,
            on_revoke,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let line_variants = label_swap_of(should_reduce_motion());
        let line = line_of(&invitation);
        let lines = use_swap(window, cx, &line, String::clone);
        let line_rows = lines.rows();
        let email = invitation.email.clone();
        let resend_id = invitation.id.clone();
        let revoke_id = invitation.id.clone();
        let line_swap = cn([swap_look(), line_swap_look()]);
        div()
            .look(presence.look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h(rems(3.5))
                            .items_center()
                            .gap_3()
                            .py_2()
                            .pr_1p5()
                            .pl_3(),
                    )
                    .child(PendingAvatar::new())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(email.clone()),
                            )
                            .child(div().look(line_swap).children(line_rows.into_iter().map(
                                |row| {
                                    SwapSlot::new(row.presence, line_variants)
                                        .key(row.key.to_string())
                                        .look(swap_slot_look())
                                        .child(
                                            div()
                                                .look(Look::new().truncate())
                                                .child(row.item.to_string()),
                                        )
                                },
                            ))),
                    )
                    .when(!is_compact, |parent| {
                        parent.child(
                            Chip::new()
                                .look(Look::new().hidden().sm(|look| look.flex()))
                                .color(theme().warning)
                                .child(ClockIcon::new().stroke_width(2.25))
                                .child("Pending"),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center())
                            .child(
                                ResendButton::new()
                                    .email(email.clone())
                                    .on_resend(move |()| on_resend.call(resend_id.clone())),
                            )
                            .child(
                                RevokeButton::new()
                                    .email(email.clone())
                                    .on_revoke(move |()| on_revoke.call(revoke_id.clone())),
                            ),
                    ),
            )
            .carried(presence)
    }
}

pub struct InvitationList {
    key: Key,
    invitations: Vec<Invitation>,
    is_compact: bool,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationList);

#[allow(dead_code)]
impl InvitationList {
    #[track_caller]
    pub fn new(invitations: Vec<Invitation>) -> Self {
        Self {
            key: Key::here(),
            invitations,
            is_compact: false,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn is_compact(mut self, is_compact: bool) -> Self {
        self.is_compact = is_compact;
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for InvitationList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitations,
            is_compact,
            on_resend,
            on_revoke,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_variants_of(should_reduce_motion());
        let rows = use_presence_list(
            window,
            cx,
            &invitations,
            |invitation: &Invitation| invitation.id.clone(),
            PresenceMode::Sync,
        );
        let invitation_rows = rows.rows();
        div()
            .look(list_surface_look())
            .role(Role::List)
            .children(invitation_rows.into_iter().map(|row| {
                InvitationRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .is_compact(is_compact)
                    .on_resend({
                        let on_resend = on_resend.clone();
                        move |event| on_resend.call(event)
                    })
                    .on_revoke({
                        let on_revoke = on_revoke.clone();
                        move |event| on_revoke.call(event)
                    })
            }))
    }
}
