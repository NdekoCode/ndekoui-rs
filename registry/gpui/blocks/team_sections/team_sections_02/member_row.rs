use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ChevronDownIcon, GithubIcon, LinkedinBrandIcon, MapPinIcon, TwitterXIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::data::{Member, SocialKind};

fn row_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .rounded(theme().radius_xl)
        .transition(Moves::COLORS | Moves::SHADOW, 200, Curve::OutStrong)
}

fn trigger_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn surface_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().card)
            .ring_color(theme().border)
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
            ])
            .dark(|look| look.bg(theme().foreground.opacity(0.04)));
    }
    Look::new().ring_color(transparent_black())
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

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

pub struct MemberRow {
    key: Key,
    member: &'static Member,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(MemberRow);

#[allow(dead_code)]
impl MemberRow {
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

impl RenderOnce for MemberRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            is_open,
            is_pressed,
            on_toggle,
            ..
        } = self;

        let bio_id = use_id(window, cx);
        let member_id = member.id;
        let own_row_look = cn([row_look(), surface_of(is_open)]);
        let own_trigger_look = cn([trigger_look(), pressed_quiet_of(is_pressed)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        div()
            .look(own_row_look)
            .child(
                html::button()
                    .look(own_trigger_look)
                    .aria_expanded(is_open)
                    .on_click(move |_| on_toggle.call(member_id))
                    .child(Avatar::new().look(Look::new().size_9()).seed(member.name))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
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
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(576.0), |look| look.flex()),
                            )
                            .child(MapPinIcon::new().look(Look::new().size_3p5()))
                            .child(member.location),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(bio_id).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_3()
                                .pl(rems(3.75))
                                .pr_4()
                                .pt_0p5()
                                .pb_4(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25)),
                                )
                                .child(member.bio),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .at_container(px(576.0), |look| look.hidden()),
                                )
                                .child(MapPinIcon::new().look(Look::new().size_3p5()))
                                .child(member.location),
                        )
                        .child(
                            div()
                                .look(Look::new().mx_neg_1p5().flex().items_center().gap_0p5())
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
                        ),
                ),
            )
    }
}
