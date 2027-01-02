use gpui::Role;
use ndekoui_gpui::icons::{MailIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::collapse::row_collapse_of;
use super::parts::people::{MEMBERS, Member, RoleName};
use super::parts::presence_avatar::{PresenceAvatar, PresenceSize};
use super::parts::role_menu::{RoleMenu, RoleTrigger};
use super::parts::sliding_count::SlidingCount;
use super::parts::teams::member_count_label_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Invitation {
    id: &'static str,
    email: &'static str,
    sent_label: &'static str,
}

const INITIAL_INVITATIONS: [Invitation; 1] = [Invitation {
    id: "priya",
    email: "priya@example.com",
    sent_label: "Invited 2 days ago",
}];

fn initial_members() -> Vec<Member> {
    MEMBERS[..5].to_vec()
}

fn invited_label_of(count: usize) -> String {
    if count == 0 {
        return "no pending invite".to_string();
    }
    if count == 1 {
        return "1 invited".to_string();
    }
    format!("{count} invited")
}

fn with_role(members: &mut [Member], member_id: &str, role: RoleName) {
    for member in members.iter_mut() {
        if member.id == member_id {
            member.role = role;
        }
    }
}

fn manager_count_of(members: &[Member]) -> usize {
    members
        .iter()
        .filter(|member| member.role == RoleName::Manager)
        .count()
}

fn is_last_manager_of(members: &[Member], member: Member) -> bool {
    let is_manager = member.role == RoleName::Manager;
    let has_one_manager = manager_count_of(members) == 1;
    is_manager && has_one_manager
}

fn removal_of(member: Member, remove: EventHandler<()>) -> Option<EventHandler<()>> {
    if member.is_you {
        return None;
    }
    Some(remove)
}

fn member_key_of(member: &Member) -> &'static str {
    member.id
}

fn invitation_key_of(invitation: &Invitation) -> &'static str {
    invitation.id
}

struct MemberRow {
    key: Key,
    member: Member,
    is_last_manager: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    members: Signal<Vec<Member>>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(
        member: Member,
        presence: PresenceRow,
        motion: PresenceMotion,
        members: Signal<Vec<Member>>,
    ) -> Self {
        Self {
            key: Key::here(),
            member,
            is_last_manager: false,
            presence,
            motion,
            members,
        }
    }

    pub fn is_last_manager(mut self, is_last_manager: bool) -> Self {
        self.is_last_manager = is_last_manager;
        self
    }
}

impl RenderOnce for MemberRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            is_last_manager,
            presence,
            motion,
            members,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let members = members;
        let member_id = member.id;
        let change_role = {
            let member_id = member_id;
            let members = members.clone();
            move |role: RoleName| {
                members.with_mut(|list| with_role(list, member_id, role));
            }
        };
        let remove = EventHandler::new(move |()| {
            members.with_mut(|list| list.retain(|candidate| candidate.id != member_id));
        });
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().py_2())
                    .child(PresenceAvatar::new(member).size(PresenceSize::Sm))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(div().look(Look::new().truncate()).child(member.name))
                                    .when(member.is_you, |parent| {
                                        parent.child(
                                            Badge::new()
                                                .variant(BadgeVariant::Secondary)
                                                .child("You"),
                                        )
                                    }),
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
                        RoleMenu::new(member.role)
                            .member_name(member.name)
                            .is_last_manager(is_last_manager)
                            .on_change(change_role)
                            .when_some(removal_of(member, remove), |parent, on_remove| {
                                parent.on_remove(move |event| on_remove.call(event))
                            })
                            .trigger(RoleTrigger::Text),
                    ),
            )
            .carried(presence)
    }
}

struct InvitationRow {
    key: Key,
    invitation: Invitation,
    presence: PresenceRow,
    motion: PresenceMotion,
    invitations: Signal<Vec<Invitation>>,
}

component!(InvitationRow);

impl InvitationRow {
    #[track_caller]
    pub fn new(
        invitation: Invitation,
        presence: PresenceRow,
        motion: PresenceMotion,
        invitations: Signal<Vec<Invitation>>,
    ) -> Self {
        Self {
            key: Key::here(),
            invitation,
            presence,
            motion,
            invitations,
        }
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invitation,
            presence,
            motion,
            invitations,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let invitations = invitations;
        let revoke = {
            let invitation = invitation.clone();
            move |_| {
                invitations.with_mut(|list| list.retain(|candidate| candidate.id != invitation.id));
            }
        };
        let revoke_label = format!("Revoke the invite to {}", invitation.email);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().py_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hairline_border()
                                    .text_color(theme().muted_foreground)
                                    .border_color(theme().foreground.opacity(0.25))
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .border_dashed(),
                            )
                            .child(MailIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(invitation.email),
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
                                    .child(invitation.sent_label),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_label(revoke_label)
                            .on_click(revoke)
                            .child(XIcon::new())
                            .child("Revoke"),
                    ),
            )
            .carried(presence)
    }
}

pub struct Teams04 {
    key: Key,
}

component!(Teams04);
ndekoui_gpui::default_new!(Teams04);

#[allow(dead_code)]
impl Teams04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let members = use_signal(window, cx, initial_members);
        let invitations = use_signal(window, cx, || INITIAL_INVITATIONS.to_vec());
        let motion = row_collapse_of(should_reduce_motion());
        let member_list = members();
        let invitation_list = invitations();
        let member_count = member_list.len();
        let invitation_count = invitation_list.len();
        let member_presence =
            use_presence_list(window, cx, &member_list, member_key_of, PresenceMode::Sync);
        let invitation_presence = use_presence_list(
            window,
            cx,
            &invitation_list,
            invitation_key_of,
            PresenceMode::Sync,
        );
        let member_rows = member_presence.rows();
        let invitation_rows = invitation_presence.rows();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w(rems(30.0))
                    .rounded(theme().radius_xl)
                    .px_4()
                    .pt_3p5()
                    .pb_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .pb_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Members of Atlas Redesign"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SlidingCount::new(member_count_label_of).value(member_count))
                            .child(div().look(Look::new()).data("aria-hidden", true).child("·"))
                            .child(SlidingCount::new(invited_label_of).value(invitation_count)),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .aria_label("Members")
                    .children(member_rows.into_iter().map(|row| {
                        MemberRow::new(row.item, row.presence, motion, members)
                            .key(row.key)
                            .is_last_manager(is_last_manager_of(&member_list, row.item))
                    }))
                    .children(invitation_rows.into_iter().map(|row| {
                        InvitationRow::new(row.item, row.presence, motion, invitations).key(row.key)
                    })),
            )
    }
}
