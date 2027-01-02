use gpui::Role;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::ISSUE;

pub struct IssuePreview {
    key: Key,
}

component!(IssuePreview);
ndekoui_gpui::default_new!(IssuePreview);

#[allow(dead_code)]
impl IssuePreview {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for IssuePreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.025))
                    .rounded(theme().radius_2xl)
                    .p_6()
                    .sm(|look| look.p_8()),
            )
            .data("aria-hidden", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_4()
                            .rounded(theme().radius_xl)
                            .p_5()
                            .shadow_css(&[
                                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                    .blur_radius(px(2.0)),
                                BoxShadow::new(px(0.0), px(12.0), black().opacity(0.14))
                                    .blur_radius(px(32.0))
                                    .spread_radius(px(-16.0)),
                            ])
                            .motion_safe(|look| look.animate(Animation::Float))
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_7())
                                    .seed(ISSUE.author.name)
                                    .role(Role::Image)
                                    .aria_label(ISSUE.author.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(ISSUE.publication),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(ISSUE.number),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(ISSUE.subject),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(relative(1.625)),
                                    )
                                    .child(ISSUE.excerpt),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(Chip::new().color(theme().info).child(ISSUE.status))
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
                                            .tabular(),
                                    )
                                    .child(ClockIcon::new().look(Look::new().size_3p5()))
                                    .child(ISSUE.sends_at),
                            ),
                    ),
            )
    }
}
