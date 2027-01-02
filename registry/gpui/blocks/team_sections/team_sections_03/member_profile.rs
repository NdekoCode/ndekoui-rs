use gpui::Role;
use ndekoui_gpui::icons::{GithubIcon, LinkedinBrandIcon, MailIcon, MapPinIcon, TwitterXIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::data::{Member, SocialKind};

fn social_icon_of(kind: SocialKind) -> AnyElement {
    match kind {
        SocialKind::Linkedin => LinkedinBrandIcon::new().into_any_element(),
        SocialKind::X => TwitterXIcon::new().into_any_element(),
        SocialKind::Github => GithubIcon::new().into_any_element(),
    }
}

fn social_name_of(kind: SocialKind) -> &'static str {
    match kind {
        SocialKind::Linkedin => "LinkedIn",
        SocialKind::X => "X",
        SocialKind::Github => "GitHub",
    }
}

fn social_label_of(name: &str, kind: SocialKind) -> String {
    let site = social_name_of(kind);
    format!("{name} on {site}")
}

pub struct MemberProfile {
    key: Key,
    member: &'static Member,
}

component!(MemberProfile);

#[allow(dead_code)]
impl MemberProfile {
    #[track_caller]
    pub fn new(member: &'static Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberProfile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        let name = member.name;
        let copy_label = format!("Copy the email address of {name}");
        div()
            .look(Look::new().grid().gap_6().at_container(px(672.0), |look| {
                look.grid_columns(&[Track::Auto, Track::Fr(1.0)]).gap_8()
            }))
            .child(
                Avatar::new()
                    .look(
                        Look::new()
                            .size_20()
                            .rounded(theme().radius_2xl)
                            .at_container(px(672.0), |look| look.size_32()),
                    )
                    .seed(member.name),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xl()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child(member.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_1()
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(member.role)
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_1())
                                            .child(MapPinIcon::new().look(Look::new().size_3p5()))
                                            .child(member.location),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_sm().line_height(rems(1.5)))
                            .child(member.bio),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Ask me about"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1p5())
                                    .role(Role::List)
                                    .children(member.topics.iter().map(|topic| {
                                        div().id(*topic).child(
                                            Badge::new()
                                                .variant(BadgeVariant::Secondary)
                                                .child(*topic),
                                        )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_4()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .rounded(theme().radius_lg)
                                            .py_1()
                                            .pl_2p5()
                                            .pr_1(),
                                    )
                                    .child(
                                        MailIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().truncate().text_size(px(13.0)))
                                            .child(member.email),
                                    )
                                    .child(CopyButton::new().text(member.email).label(copy_label)),
                            )
                            .child(
                                div()
                                    .look(Look::new().mx_neg_1p5().flex().items_center().gap_0p5())
                                    .role(Role::List)
                                    .children(member.socials.iter().map(|social| {
                                        div().id(social_name_of(social.kind)).child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::IconSm)
                                                .aria_label(social_label_of(name, social.kind))
                                                .href(social.href)
                                                .child(social_icon_of(social.kind)),
                                        )
                                    })),
                            ),
                    ),
            )
    }
}
