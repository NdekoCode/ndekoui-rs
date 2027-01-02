use gpui::Role;
use ndekoui_gpui::icons::{GithubIcon, LinkedinBrandIcon, MapPinIcon, TwitterXIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Member, SocialKind};
use super::member_bio::MemberBio;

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

pub struct MemberCard {
    key: Key,
    member: &'static Member,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(MemberCard);

#[allow(dead_code)]
impl MemberCard {
    #[track_caller]
    pub fn new(member: &'static Member) -> Self {
        Self {
            key: Key::here(),
            member,
            is_open: false,
            is_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for MemberCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member,
            is_open,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let member_id = member.id;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .h_full()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(Avatar::new().look(Look::new().size_12()).seed(member.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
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
                                            .text_size(px(13.0)),
                                    )
                                    .child(member.role),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        MapPinIcon::new()
                                            .look(Look::new().size_3p5().flex_shrink_0()),
                                    )
                                    .child(
                                        div().look(Look::new().truncate()).child(member.location),
                                    ),
                            ),
                    ),
            )
            .child(
                MemberBio::new()
                    .name(member.name)
                    .bio(member.bio)
                    .is_open(is_open)
                    .is_pressed(is_pressed)
                    .on_toggle(move |()| on_toggle.call(member_id)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1p5()
                            .mt_auto()
                            .flex()
                            .items_center()
                            .gap_0p5(),
                    )
                    .role(Role::List)
                    .children(member.socials.iter().map(|social| {
                        div().id(social_name_of(social.kind)).child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(social_label_of(member.name, social.kind))
                                .href(social.href)
                                .child(social_icon_of(social.kind)),
                        )
                    })),
            )
    }
}
