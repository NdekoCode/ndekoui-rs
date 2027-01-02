use gpui::Role;
use ndekoui_gpui::icons::{ClockIcon, EllipsisIcon, MailIcon, SendIcon, TrashIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{Invitation, role_label_of};
use super::member_parts::{
    SwapSlot, label_swap_of, row_presence_of, table_grid_look, table_row_height_look,
};

fn sent_cell_look() -> Look {
    Look::new()
        .hairline_l()
        .border_color(theme().border)
        .text_color(theme().muted_foreground)
        .hidden()
        .min_w_0()
        .items_center()
        .gap_2p5()
        .px_4()
        .py_3()
        .text_xs()
        .line_height(rems(1.0))
        .md(|look| look.col_span(2).flex())
        .xl(|look| look.col_span(4))
}

fn sent_key_of(label: &&'static str) -> &'static str {
    label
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

struct SentLabel {
    key: Key,
    label: &'static str,
}

component!(SentLabel);

impl SentLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for SentLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = label_swap_of(should_reduce_motion());
        let labels = use_swap(window, cx, &label, sent_key_of);
        let label_rows = labels.rows();
        div()
            .look(Look::new().relative().flex().min_w_0())
            .children(label_rows.into_iter().map(|row| {
                SwapSlot::new(row.presence, variants)
                    .key(row.key)
                    .look(Look::new().truncate())
                    .child(row.item.to_string())
            }))
    }
}

struct PendingChip {
    key: Key,
}

component!(PendingChip);

impl PendingChip {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PendingChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Chip::new()
            .color(theme().warning)
            .child(ClockIcon::new().stroke_width(2.25))
            .child("Pending")
    }
}

pub struct InvitationRow {
    key: Key,
    invitation: Invitation,
    presence: PresenceRow,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(InvitationRow);

#[allow(dead_code)]
impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            invitation,
            presence,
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
            presence,
            on_resend,
            on_revoke,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let row_presence = use_row_presence(window, cx, presence, row_motion);
        let role_label = role_label_of(invitation.role);
        let role_line = format!("Invited as {role_label}");
        let resend_id = invitation.id.clone();
        let revoke_id = invitation.id.clone();
        let email = invitation.email;
        let trigger_label = format!("Actions for the invitation of {email}");
        let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([
            trigger_look,
            Look::new().text_color(theme().muted_foreground),
        ]);
        let row_look = cn([table_grid_look(), Look::new().bg(theme().card)]);
        let name_cell_look = cn([
            table_row_height_look(),
            Look::new()
                .flex()
                .min_w_0()
                .items_center()
                .gap_3()
                .px_4()
                .py_3(),
        ]);
        div()
            .look(cn([row_look, row_presence.look()]))
            .role(Role::Row)
            .child(
                div()
                    .look(name_cell_look)
                    .role(Role::Cell)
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
                    .look(sent_cell_look())
                    .role(Role::Cell)
                    .child(PendingChip::new())
                    .child(SentLabel::new().label(invitation.sent_label)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().md(|look| look.hidden()))
                    .role(Role::Cell)
                    .child(PendingChip::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .md(|look| look.hairline_l()),
                    )
                    .role(Role::Cell)
                    .child(
                        DropdownMenu::new()
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(trigger_look)
                                    .aria_label(trigger_label)
                                    .child(EllipsisIcon::new()),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().w_48())
                                    .align(Align::End)
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(move |_| on_resend.call(resend_id.clone()))
                                            .child(SendIcon::new())
                                            .child("Resend invitation"),
                                    )
                                    .child(DropdownMenuSeparator::new())
                                    .child(
                                        DropdownMenuItem::new()
                                            .variant(DropdownMenuItemVariant::Destructive)
                                            .on_click(move |_| on_revoke.call(revoke_id.clone()))
                                            .child(TrashIcon::new())
                                            .child("Revoke invitation"),
                                    ),
                            ),
                    ),
            )
            .carried(row_presence)
    }
}
