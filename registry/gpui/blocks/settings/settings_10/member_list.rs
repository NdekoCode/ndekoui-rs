use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{SearchIcon, UserMinusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::invite::role_choices;
use super::model::{EVERYONE, Member, ROLES, RoleName, Team};

fn filter_choices() -> Vec<Choice> {
    let mut choices = role_choices(&ROLES);
    choices.insert(0, Choice::new(EVERYONE, EVERYONE));
    choices
}

struct MemberRow {
    key: Key,
    member: Member,
    team: Signal<Team>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: Member, team: Signal<Team>) -> Self {
        Self {
            key: Key::here(),
            member,
            team,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, team, .. } = self;

        let team = team;
        let id = member.id;
        let is_last_owner = team.read().is_last_owner(&member);
        div()
            .look(Look::new().flex().items_center().gap_3().py_2p5())
            .child(Avatar::new().look(Look::new().size_9()).seed(member.name))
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
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(member.name))
                            .when(member.is_you, |parent| {
                                parent.child(
                                    Badge::new().variant(BadgeVariant::Secondary).child("You"),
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
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .w_24()
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(672.0), |look| look.block()),
                    )
                    .child(member.seen),
            )
            .map(|parent| {
                if is_last_owner {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .px_2()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(672.0), |look| look.w(rems(8.5))),
                            )
                            .child("Only owner"),
                    );
                }
                parent
                    .child(
                        ChoiceMenu::new(role_choices(&ROLES))
                            .look(Look::new().w_24().flex_shrink_0())
                            .label(format!("Role of {}", member.name))
                            .value(member.role.label())
                            .on_change({
                                let team = team.clone();
                                move |label: String| {
                                    team.write().change_role(id, RoleName::named(&label))
                                }
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("Remove {}", member.name))
                            .on_click(move |_| team.write().ask_to_remove(&member))
                            .child(UserMinusIcon::new()),
                    )
            })
    }
}

pub struct RemoveDialog {
    key: Key,
    team: Signal<Team>,
}

component!(RemoveDialog);

#[allow(dead_code)]
impl RemoveDialog {
    #[track_caller]
    pub fn new(team: Signal<Team>) -> Self {
        Self {
            key: Key::here(),
            team,
        }
    }
}

impl RenderOnce for RemoveDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { team, .. } = self;

        let team = team;
        let is_open = team.read().leaving.is_some();
        let name = team.read().leaving_name;
        AlertDialog::new()
            .open(is_open)
            .on_open_change({
                let team = team.clone();
                move |next: bool| {
                    if !next {
                        team.write().leaving = None;
                    }
                }
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child(format!("Remove {name}")))
                            .child(AlertDialogDescription::new().child(
                                "Their work stays here. They need a new invitation to come back.",
                            )),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep them"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| team.write().remove())
                                    .child(UserMinusIcon::new())
                                    .child("Remove member"),
                            ),
                    ),
            )
    }
}

pub struct MemberList {
    key: Key,
    team: Signal<Team>,
}

roots!(MemberList);

#[allow(dead_code)]
impl MemberList {
    #[track_caller]
    pub fn new(team: Signal<Team>) -> Self {
        Self {
            key: Key::here(),
            team,
        }
    }
}

impl RenderRoots for MemberList {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { team, .. } = self;

        let team = team;
        let shown = team.read().shown();
        let query = team.read().query.clone();
        let filter = team.read().filter.clone();
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        div()
                            .look(Look::new().relative().min_w_0().flex_1())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search a member")
                                    .placeholder("Search a member")
                                    .value(query)
                                    .on_value_change({
                                        let team = team.clone();
                                        move |text: String| team.write().query = text
                                    }),
                            ),
                    )
                    .child(
                        ChoiceMenu::new(filter_choices())
                            .look(
                                Look::new()
                                    .w(rems(7.0))
                                    .at_container(px(512.0), |look| look.w_32()),
                            )
                            .label("Shown roles")
                            .value(filter)
                            .on_change({
                                let team = team.clone();
                                move |label: String| team.write().filter = label
                            }),
                    ),
            )
            .map(|parent| {
                if shown.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("No member matches")
                            .description("Try another name or show every role.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| team.write().clear_filters())
                                    .child("Show everyone"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .role(Role::List)
                        .children(
                            shown.into_iter().map(|member| {
                                MemberRow::new(member, team).key(member.id.to_string())
                            }),
                        ),
                )
            })
    }
}
