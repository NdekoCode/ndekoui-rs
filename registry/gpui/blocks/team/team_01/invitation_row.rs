use ndekoui_gpui::effect::Timer;
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, LoaderCircleIcon, MailIcon, SendIcon, TrashIcon};
use ndekoui_gpui::motion::{PresenceMotion, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;

use super::data::{Invitation, role_label_of};
use super::member_parts::{
    SwapSlot, icon_swap_of, label_swap_of, member_card_height_look, member_grid_look, restart, stop,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResendState {
    Idle,
    Sending,
    Sent,
}

const SENDING_MS: u64 = 700;

const SENT_MS: u64 = 1400;

const REVOKE_ARMED_MS: u64 = 4000;

fn swap_look() -> Look {
    Look::new().relative().flex().items_center()
}

fn swap_slot_look() -> Look {
    Look::new().flex().items_center().whitespace_nowrap()
}

fn revoke_look() -> Look {
    Look::new().hover(|look| look.text_color(theme().destructive_ink))
}

fn revoke_armed_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.1))
        .text_color(theme().destructive_ink)
}

fn row_outline_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .rounded(theme().radius_xl)
        .border_dashed()
}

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

fn revoke_look_of(is_armed: bool) -> Look {
    if is_armed {
        return cn([revoke_look(), revoke_armed_look()]);
    }
    revoke_look()
}

struct TextSwap {
    key: Key,
    text: &'static str,
    motion: PresenceMotion,
    look: Look,
}

component!(TextSwap);

impl TextSwap {
    #[track_caller]
    pub fn new(motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: "",
            motion,
            look: Look::new(),
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TextSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text, motion, look, ..
        } = self;

        let texts = use_swap(window, cx, &text, |text: &&'static str| *text);
        let text_rows = texts.rows();
        let looks = cn([swap_look(), look]);
        div().look(looks).children(text_rows.into_iter().map(|row| {
            SwapSlot::new(row.presence, motion)
                .key(row.key)
                .look(swap_slot_look())
                .child(row.item.to_string())
        }))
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
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border_dashed(),
                    )
                    .child(MailIcon::new().look(Look::new().size_4())),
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
                                    .size_4()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            )
                            .child(
                                ClockIcon::new()
                                    .look(Look::new().size_2p5())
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
        let icon_variants = icon_swap_of(should_reduce_motion());
        let label_variants = label_swap_of(should_reduce_motion());
        let current = state();
        let glyphs = use_swap(window, cx, &current, resend_key_of);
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
        let aria_label = format!("Send the invitation to {email} again");
        Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .aria_label(aria_label)
            .aria_busy(is_sending)
            .on_click(resend)
            .child(
                div()
                    .look(swap_look())
                    .children(glyph_rows.into_iter().map(|row| {
                        SwapSlot::new(row.presence, icon_variants)
                            .key(row.key)
                            .look(swap_slot_look())
                            .child(resend_glyph_of(row.item))
                    })),
            )
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(TextSwap::new(label_variants).text(label)),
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
        let label_variants = label_swap_of(should_reduce_motion());
        let armed = is_armed();
        let label = revoke_label_of(armed);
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
        let aria_label = revoke_aria_label_of(armed, &email);
        let looks = revoke_look_of(armed);
        Button::new()
            .look(looks)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .aria_label(aria_label)
            .on_click(press)
            .on_blur(disarm)
            .child(TrashIcon::new())
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .child(TextSwap::new(label_variants).text(label)),
            )
    }
}

pub struct InvitationRow {
    key: Key,
    invitation: Invitation,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationRow);

#[allow(dead_code)]
impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation) -> Self {
        Self {
            key: Key::here(),
            invitation,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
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
            on_resend,
            on_revoke,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_swap_of(should_reduce_motion());
        let role_label = role_label_of(invitation.role);
        let role_line = format!("Invited as {role_label}");
        let sent_label = invitation.sent_label;
        let resend_id = invitation.id.clone();
        let revoke_id = invitation.id.clone();
        let resend = move |()| on_resend.call(resend_id.clone());
        let revoke = move |()| on_revoke.call(revoke_id.clone());
        let row_look = cn([
            member_grid_look(),
            member_card_height_look(),
            row_outline_look(),
        ]);
        let email = invitation.email;
        div()
            .look(row_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span_full()
                            .flex()
                            .min_w_0()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .py_3()
                            .xl(|look| look.col_span(1)),
                    )
                    .child(PendingAvatar::new())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(email.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(role_line),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().foreground.opacity(0.2))
                            .col_span_full()
                            .flex()
                            .min_w_0()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .border_dashed()
                            .px_4()
                            .pb_3()
                            .xl(|look| look.hairline_l().col_span(5).py_3()),
                    )
                    .child(
                        Chip::new()
                            .color(theme().warning)
                            .child(ClockIcon::new().stroke_width(2.25))
                            .child("Pending"),
                    )
                    .child(
                        TextSwap::new(label_variants)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .text(sent_label),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(ResendButton::new().email(email.clone()).on_resend(resend))
                            .child(RevokeButton::new().email(email).on_revoke(revoke)),
                    ),
            )
    }
}
