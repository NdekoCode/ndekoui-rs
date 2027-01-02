use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{MailIcon, MailPlusIcon, RefreshCwIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{Invitation, RoleName, Team};

pub fn role_choices(roles: &[RoleName]) -> Vec<Choice> {
    let roles = roles.iter();
    let choices = roles.map(|role| Choice::new(role.label(), role.label()));
    choices.collect()
}

pub struct InviteForm {
    key: Key,
    team: Signal<Team>,
}

component!(InviteForm);

#[allow(dead_code)]
impl InviteForm {
    #[track_caller]
    pub fn new(team: Signal<Team>) -> Self {
        Self {
            key: Key::here(),
            team,
        }
    }
}

impl RenderOnce for InviteForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { team, .. } = self;

        let team = team;
        let email = team.read().email.clone();
        let error = team.read().email_error.clone();
        let role = team.read().role;
        let invite = {
            let team = team.clone();
            move |_: FormEvent| {
                prevent_default();
                team.write().invite();
            }
        };
        control::form(
            invite,
            div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .at_container(px(576.0), |look| look.flex_row().items_start()),
                        )
                        .child(
                            Field::new()
                                .look(Look::new().min_w_0().flex_1().gap_0())
                                .invalid(error.is_some())
                                .child(
                                    FieldLabel::new()
                                        .look(Look::new().sr_only())
                                        .child("Email to invite"),
                                )
                                .child(
                                    Input::new()
                                        .r#type("email")
                                        .value(email)
                                        .placeholder("ana@studio.example")
                                        .on_value_change({
                                            let team = team.clone();
                                            move |text: String| team.write().change_email(text)
                                        }),
                                )
                                .child(ErrorPresence::new().error(error)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    ChoiceMenu::new(role_choices(&[
                                        RoleName::Admin,
                                        RoleName::Editor,
                                        RoleName::Viewer,
                                    ]))
                                    .look(Look::new().w(rems(7.0)))
                                    .label("Role")
                                    .value(role.label())
                                    .on_change(
                                        move |label: String| {
                                            team.write().role = RoleName::named(&label);
                                        },
                                    ),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .flex_1()
                                                .at_container(px(576.0), |look| look.flex_none()),
                                        )
                                        .r#type("submit")
                                        .child(MailPlusIcon::new())
                                        .child("Send invitation"),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(format!("{}: {}", role.label(), role.hint())),
                ),
        )
    }
}

fn details_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .truncate()
        .text_xs()
        .line_height(rems(1.0))
}

/// Where the badge has no room, the line says it is expired.
fn details_of(invitation: &Invitation) -> Vec<AnyElement> {
    let details = format!("{}, {}", invitation.role.label(), invitation.sent);
    if !invitation.is_expired {
        let line = div().look(details_look()).child(details);
        return vec![line.into_any_element()];
    }
    let narrow_look = details_look().at_container(px(512.0), |look| look.hidden());
    let wide_look = details_look().below_container(px(512.0), |look| look.hidden());
    let narrow = div().look(narrow_look).child(format!("Expired, {details}"));
    let wide = div().look(wide_look).child(details);
    vec![narrow.into_any_element(), wide.into_any_element()]
}

pub struct InvitationRow {
    key: Key,
    invitation: Invitation,
    team: Signal<Team>,
}

component!(InvitationRow);

#[allow(dead_code)]
impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: Invitation, team: Signal<Team>) -> Self {
        Self {
            key: Key::here(),
            invitation,
            team,
        }
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invitation, team, ..
        } = self;

        let team = team;
        let email = invitation.email.clone();
        let revoked = invitation.email.clone();
        let shown = invitation.email.clone();
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_2p5()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .child(MailIcon::new().look(Look::new().size_4())),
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
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(shown.clone()),
                    )
                    .children(details_of(&invitation)),
            )
            .when(invitation.is_expired, |parent| {
                parent.child(
                    Badge::new()
                        .look(
                            Look::new()
                                .hidden()
                                .at_container(px(512.0), |look| look.flex()),
                        )
                        .variant(BadgeVariant::Warning)
                        .child("Expired"),
                )
            })
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Send again to {shown}"))
                    .on_click({
                        let team = team.clone();
                        move |_| team.write().resend(&email)
                    })
                    .child(RefreshCwIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Withdraw the invitation of {shown}"))
                    .on_click(move |_| team.write().revoke(&revoked))
                    .child(XIcon::new()),
            )
    }
}
