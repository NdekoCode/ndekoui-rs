use ndekoui_gpui::icons::MailIcon;
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Invitation, role_label_of};
use super::member_parts::{member_card_height_look, member_grid_look, swap_variants_of};

fn row_outline_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .rounded(theme().radius_xl)
        .border_dashed()
}

fn revoke_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .hover(|look| {
            look.bg(theme().destructive.opacity(0.1))
                .text_color(theme().destructive_ink)
        })
}

fn sent_line_of(sent_label: &str) -> String {
    format!("Waiting for them to join · {sent_label}")
}

fn sent_key_of(sent_label: &&'static str) -> &'static str {
    sent_label
}

struct SentLine {
    key: Key,
    sent_label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SentLine);

impl SentLine {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            sent_label: "",
            presence,
            motion,
        }
    }

    pub fn sent_label(mut self, sent_label: &'static str) -> Self {
        self.sent_label = sent_label;
        self
    }
}

impl RenderOnce for SentLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sent_label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let line = sent_line_of(sent_label);
        div().look(presence.look()).child(line).carried(presence)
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
        let variants = swap_variants_of(should_reduce_motion());
        let role_label = role_label_of(invitation.role);
        let role_line = format!("Invited as {role_label}");
        let sent_lines = use_swap(window, cx, &invitation.sent_label, sent_key_of);
        let line_rows = sent_lines.rows();
        let resend_id = invitation.id.clone();
        let revoke_id = invitation.id;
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
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full(),
                            )
                            .child(MailIcon::new().look(Look::new().size_4())),
                    )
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
                                    .child(email),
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
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .relative()
                                    .flex()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .children(line_rows.into_iter().map(|row| {
                                SentLine::new(row.presence, variants)
                                    .key(row.key)
                                    .sent_label(row.item)
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_resend.call(resend_id.clone()))
                                    .child("Resend"),
                            )
                            .child(
                                Button::new()
                                    .look(revoke_look())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_revoke.call(revoke_id.clone()))
                                    .child("Revoke"),
                            ),
                    ),
            )
    }
}
