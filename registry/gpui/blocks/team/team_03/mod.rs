pub mod data;
pub mod email_chips_field;
pub mod invitation_list;
pub mod invite_sheet;

use gpui::Role;
use ndekoui_gpui::icons::{MailIcon, UserRoundPlusIcon};
use ndekoui_gpui::motion::{
    PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{
    CURRENT_USER_NAME, Invitation, MEMBERS, RoleName, TEAM_NAME, first_invitations, role_label_of,
};
use self::invitation_list::{InvitationList, list_surface_look};
use self::invite_sheet::{InviteSheet, InviteTab};

const SWITCH_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const SWITCH_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const SWITCH: PresenceMotion = PresenceMotion {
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
    transition: SWITCH_IN,
    delay: 0.0,
    exit_transition: SWITCH_OUT,
    exit_delay: 0.0,
};

const LIST_KEY: &str = "list";

const EMPTY_KEY: &str = "empty";

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_10()
        .text_center()
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn invitation_of(email: &str, role: RoleName) -> Invitation {
    Invitation {
        id: format!("invite-{email}"),
        email: email.to_string(),
        role,
        invited_by: CURRENT_USER_NAME,
        sent_label: "Sent just now",
    }
}

fn with_created(previous: &[Invitation], emails: &[String], role: RoleName) -> Vec<Invitation> {
    let mut next = Vec::new();
    for email in emails {
        next.push(invitation_of(email, role));
    }
    next.extend_from_slice(previous);
    next
}

fn mark_resent(invitations: &mut [Invitation], invitation_id: &str) {
    for invitation in invitations.iter_mut() {
        if invitation.id == invitation_id {
            invitation.sent_label = "Sent again just now";
        }
    }
}

fn slot_key_of(invitations: &[Invitation]) -> &'static str {
    if invitations.is_empty() {
        return EMPTY_KEY;
    }
    LIST_KEY
}

struct PendingSlot {
    key: Key,
    slot: &'static str,
    invitations: Vec<Invitation>,
    presence: PresenceRow,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
    on_invite: EventHandler<()>,
}

component!(PendingSlot);

impl PendingSlot {
    #[track_caller]
    pub fn new(invitations: Vec<Invitation>, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            slot: "",
            invitations,
            presence,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
            on_invite: Callback::new(|_| {}),
        }
    }

    pub fn slot(mut self, slot: &'static str) -> Self {
        self.slot = slot;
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

    pub fn on_invite(mut self, on_invite: impl Fn(()) + 'static) -> Self {
        self.on_invite = Callback::new(on_invite);
        self
    }
}

impl RenderOnce for PendingSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            slot,
            invitations,
            presence,
            on_resend,
            on_revoke,
            on_invite,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, SWITCH);
        if slot == EMPTY_KEY {
            return div()
                .look(cn([empty_look(), presence.look()]))
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("No pending invitation"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    "Everyone you invited has joined or the invitation was revoked",
                                ),
                        ),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| on_invite.call(()))
                        .child("Invite people"),
                )
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(presence.look())
            .child(
                InvitationList::new(invitations)
                    .on_resend(move |event| on_resend.call(event))
                    .on_revoke(move |event| on_revoke.call(event)),
            )
            .carried(presence)
            .into_any_element()
    }
}

struct PendingSection {
    key: Key,
    invitations: Vec<Invitation>,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
    on_invite: EventHandler<()>,
}

component!(PendingSection);

impl PendingSection {
    #[track_caller]
    pub fn new(invitations: Vec<Invitation>) -> Self {
        Self {
            key: Key::here(),
            invitations,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
            on_invite: Callback::new(|_| {}),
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

    pub fn on_invite(mut self, on_invite: impl Fn(()) + 'static) -> Self {
        self.on_invite = Callback::new(on_invite);
        self
    }
}

impl RenderOnce for PendingSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitations,
            on_resend,
            on_revoke,
            on_invite,
            ..
        } = self;

        let count = invitations.len();
        let slots = use_swap(window, cx, &invitations, |list: &Vec<Invitation>| {
            slot_key_of(list)
        });
        let slot_rows = slots.rows();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Pending invitations"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count.to_string()),
                    ),
            )
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    slot_rows.into_iter().map(|row| {
                        PendingSlot::new(row.item, row.presence)
                            .key(row.key)
                            .slot(row.key)
                            .on_resend({
                                let on_resend = on_resend.clone();
                                move |event| on_resend.call(event)
                            })
                            .on_revoke({
                                let on_revoke = on_revoke.clone();
                                move |event| on_revoke.call(event)
                            })
                            .on_invite({
                                let on_invite = on_invite.clone();
                                move |event| on_invite.call(event)
                            })
                    }),
                )),
            )
    }
}

struct MembersSection {
    key: Key,
}

component!(MembersSection);

impl MembersSection {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MembersSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let member_count = MEMBERS.len();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Members"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(member_count.to_string()),
                    ),
            )
            .child(
                div()
                    .look(list_surface_look())
                    .role(Role::List)
                    .children(MEMBERS.iter().map(|member| {
                        div()
                            .id(member.email)
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h(rems(3.5))
                                    .items_center()
                                    .gap_3()
                                    .px_3()
                                    .py_2p5(),
                            )
                            .child(Avatar::new().seed(member.name))
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(member.name),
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
                                            .child(member.email),
                                    ),
                            )
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child(role_label_of(member.role)),
                            )
                    })),
            )
    }
}

pub struct Team03 {
    key: Key,
}

component!(Team03);
ndekoui_gpui::default_new!(Team03);

#[allow(dead_code)]
impl Team03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Team03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let invitations = use_signal(window, cx, first_invitations);
        let is_sheet_open = use_signal(window, cx, || false);
        let sheet_tab = use_signal(window, cx, || InviteTab::Invite);
        let listed = invitations();
        let pending_count = listed.len();
        let member_text = count_label(MEMBERS.len(), "member", "members");
        let pending_text = count_label(pending_count, "pending invitation", "pending invitations");
        let open_invite = {
            let is_sheet_open = is_sheet_open.clone();
            let sheet_tab = sheet_tab.clone();
            move || {
                sheet_tab.set(InviteTab::Invite);
                is_sheet_open.set(true);
            }
        };
        let open_invited = {
            let is_sheet_open = is_sheet_open.clone();
            let sheet_tab = sheet_tab.clone();
            move |_| {
                sheet_tab.set(InviteTab::Invited);
                is_sheet_open.set(true);
            }
        };
        let send = {
            let invitations = invitations.clone();
            move |(emails, role): (Vec<String>, RoleName)| {
                let next = with_created(&invitations.peek(), &emails, role);
                invitations.set(next);
            }
        };
        let resend = {
            let invitations = invitations.clone();
            move |invitation_id: String| {
                mark_resent(&mut invitations.write(), &invitation_id);
            }
        };
        let revoke = {
            let invitations = invitations.clone();
            move |invitation_id: String| {
                let mut list = invitations.write();
                list.retain(|invitation| invitation.id != invitation_id);
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(format!("{TEAM_NAME} team")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{member_text} · {pending_text}")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().hidden().sm(|look| look.flex()))
                                    .variant(ButtonVariant::Outline)
                                    .on_click(open_invited)
                                    .child(MailIcon::new())
                                    .child("Invited"),
                            )
                            .child(
                                Button::new()
                                    .on_click({
                                        let open_invite = open_invite.clone();
                                        move |_| open_invite()
                                    })
                                    .child(UserRoundPlusIcon::new())
                                    .child("Invite people"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        PendingSection::new(listed)
                            .on_resend(resend)
                            .on_revoke(revoke)
                            .on_invite(move |()| open_invite()),
                    )
                    .child(MembersSection::new()),
            )
            .child(
                InviteSheet::new(sheet_tab(), MEMBERS, invitations)
                    .open(is_sheet_open())
                    .on_open_change(move |open: bool| is_sheet_open.set(open))
                    .on_tab_change(move |tab: InviteTab| sheet_tab.set(tab))
                    .team_name(TEAM_NAME)
                    .on_send(send)
                    .on_resend(resend)
                    .on_revoke(revoke),
            )
    }
}
