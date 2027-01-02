use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

use super::choice_select::ChoiceSelect;
use super::data::{INVITE_LIMIT, Invite, ROLES, Step, filled_count_of, invites_label_of};
use super::parts::StepTitle;
use super::session::Session;
use super::steps::BackButton;

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_2()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(-0.375)).opacity(0.0))
}

struct InviteRow {
    key: Key,
    session: Session,
    invite: Invite,
    position: usize,
    can_remove: bool,
}

component!(InviteRow);

impl InviteRow {
    #[track_caller]
    pub fn new(session: Session, invite: Invite) -> Self {
        Self {
            key: Key::here(),
            session,
            invite,
            position: 0,
            can_remove: false,
        }
    }

    pub fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    pub fn can_remove(mut self, can_remove: bool) -> Self {
        self.can_remove = can_remove;
        self
    }
}

impl RenderOnce for InviteRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            session,
            invite,
            position,
            can_remove,
            ..
        } = self;

        let id = invite.id;
        let has_error = invite.error.is_some();
        div()
            .look(row_look())
            .child(
                Field::new()
                    .look(Look::new().min_w_0().flex_1().gap_0())
                    .invalid(has_error)
                    .child(
                        Input::new()
                            .r#type("email")
                            .aria_label(format!("Email of person {position}"))
                            .placeholder("name@company.com")
                            .value(invite.email.clone())
                            .on_value_change({
                                let id = id.clone();
                                let session = session.clone();
                                move |next: String| {
                                    session.change_invite(id, |invite| {
                                        invite.email = next;
                                        invite.error = None;
                                    });
                                }
                            }),
                    )
                    .child(ErrorPresence::new().error(invite.error.clone())),
            )
            .child(
                div().look(Look::new().w(rems(7.0)).flex_shrink_0()).child(
                    ChoiceSelect::new(&ROLES)
                        .label(format!("Role of person {position}"))
                        .value(invite.role.clone())
                        .on_change({
                            let id = id.clone();
                            let session = session.clone();
                            move |next: String| {
                                session.change_invite(id, |invite| invite.role = next);
                            }
                        }),
                ),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label(format!("Remove person {position}"))
                    .disabled(!can_remove)
                    .on_click(move |_| session.remove_invite(id))
                    .child(XIcon::new()),
            )
    }
}

pub struct InviteStep {
    key: Key,
    session: Session,
}

roots!(InviteStep);

#[allow(dead_code)]
impl InviteStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for InviteStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let invites = session.invites.cloned();
        let row_count = invites.len();
        let is_full = row_count == INVITE_LIMIT;
        let filled_count = filled_count_of(&invites);
        Roots::new()
            .child(
                StepTitle::new()
                    .title("Who works with you?")
                    .takes_focus(true)
                    .child("They get an email when the workspace is ready."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.save_invites();
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::List)
                            .children(invites.into_iter().enumerate().map(|(index, invite)| {
                                InviteRow::new(session, invite.clone())
                                    .key(invite.id)
                                    .position(index + 1)
                                    .can_remove(row_count > 1)
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .disabled(is_full)
                                    .focusable_when_disabled(true)
                                    .on_click({
                                        let session = session.clone();
                                        move |_| session.add_invite()
                                    })
                                    .child(PlusIcon::new())
                                    .child("Add a person"),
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
                                    .child(format!("Up to {INVITE_LIMIT} for now")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(BackButton::new(session, Step::Details))
                            .child(
                                SubmitButton::new()
                                    .look(Look::new().min_w_0().flex_1())
                                    .label(invites_label_of(filled_count))
                                    .working_label("Saving")
                                    .is_working(false),
                            ),
                    ),
            ))
    }
}
