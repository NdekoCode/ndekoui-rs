use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{Scene, Step, scene_of};

fn row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.035))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
}

struct SceneCard {
    key: Key,
    scene: Scene,
}

component!(SceneCard);

impl SceneCard {
    #[track_caller]
    pub fn new(scene: Scene) -> Self {
        Self {
            key: Key::here(),
            scene,
        }
    }
}

impl RenderOnce for SceneCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { scene, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[
                        BoxShadow::new(px(0.0), px(4.0), black().opacity(0.05))
                            .blur_radius(px(6.0))
                            .spread_radius(px(-1.0)),
                        BoxShadow::new(px(0.0), px(2.0), black().opacity(0.05))
                            .blur_radius(px(4.0))
                            .spread_radius(px(-2.0)),
                    ]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(scene.card_title),
            )
            .children(scene.rows.into_iter().map(|(label, state)| {
                div()
                    .id(label)
                    .look(row_look())
                    .child(Avatar::new().look(Look::new().size_7()).seed(label))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(state),
                    )
            }))
    }
}

pub struct FlowAside {
    key: Key,
    step: Step,
}

component!(FlowAside);

#[allow(dead_code)]
impl FlowAside {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for FlowAside {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let scene = scene_of(step);
        div()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .relative()
                    .hidden()
                    .overflow_hidden()
                    .rounded(theme().radius_2xl)
                    .p_10()
                    .lg(|look| look.flex().flex_col().justify_center()),
            )
            .role(Role::Complementary)
            .child(Wash::new().shape(WashShape::Cover))
            .child(StepSwap::new().step_key(scene.key).content(move || {
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(28.0))
                            .flex_col()
                            .gap_8(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child(scene.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(scene.line),
                            ),
                    )
                    .child(SceneCard::new(scene))
            }))
    }
}
