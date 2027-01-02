pub mod choice_menu;
pub mod invite;
pub mod member_list;
pub mod model;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::invite::{InvitationRow, InviteForm};
use self::member_list::{MemberList, RemoveDialog};
use self::model::Team;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub struct Settings10 {
    key: Key,
}

component!(Settings10);
ndekoui_gpui::default_new!(Settings10);

#[allow(dead_code)]
impl Settings10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let team = use_signal(window, cx, Team::new);
        let invitations = team.read().invitations.clone();
        let has_invitations = !invitations.is_empty();
        let seats = team.read().seats_text();
        let message = team.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Members"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "Who works here and what each person can change.",
                                            ),
                                    ),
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
                                    .child(seats),
                            ),
                    )
                    .child(
                        div()
                            .look(card_look())
                            .role(Role::Region)
                            .aria_label("Invitations")
                            .child(InviteForm::new(team))
                            .when(has_invitations, |parent| {
                                parent.child(
                                    div()
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Waiting for an answer"),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col())
                                                .role(Role::List)
                                                .children(invitations.into_iter().map(
                                                    |invitation| {
                                                        InvitationRow::new(invitation.clone(), team)
                                                            .key(invitation.email.clone())
                                                    },
                                                )),
                                        ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(cn([card_look(), Look::new().min_w_0()]))
                            .role(Role::Region)
                            .aria_label("Members")
                            .children(MemberList::new(team).roots(window, cx)),
                    ),
            )
            .child(RemoveDialog::new(team))
            .child(LiveRegion::new().message(message))
    }
}
