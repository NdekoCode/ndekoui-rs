use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{RequestId, RequestSeed, Risk, agent_of};
use super::session::Decision;

fn risk_word_of(risk: Risk) -> &'static str {
    match risk {
        Risk::Low => "Low risk",
        Risk::Medium => "Medium risk",
        Risk::High => "High risk",
    }
}

fn risk_variant_of(risk: Risk) -> BadgeVariant {
    match risk {
        Risk::Low => BadgeVariant::Secondary,
        Risk::Medium => BadgeVariant::Warning,
        Risk::High => BadgeVariant::Destructive,
    }
}

fn is_pressed_control(pressed: Option<&'static str>, control: &str) -> bool {
    pressed.is_some_and(|name| name == control)
}

pub struct RequestRow {
    key: Key,
    request: &'static RequestSeed,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
}

component!(RequestRow);

#[allow(dead_code)]
impl RequestRow {
    #[track_caller]
    pub fn new(request: &'static RequestSeed) -> Self {
        Self {
            key: Key::here(),
            request,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RequestId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            request,
            pressed,
            on_decide,
            ..
        } = self;

        let agent = agent_of(request.agent_id);
        let color = series_color_of(agent.series);
        let request_value = request.id.value();
        let allow_control = format!("allow-{request_value}");
        let deny_control = format!("deny-{request_value}");
        let is_allow_pressed = is_pressed_control(pressed, &allow_control);
        let is_deny_pressed = is_pressed_control(pressed, &deny_control);
        let allow_look = pressed_solid_of(is_allow_pressed);
        let deny_look = pressed_quiet_of(is_deny_pressed);
        let risk_variant = risk_variant_of(request.risk);
        let risk_word = risk_word_of(request.risk);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_x_3()
                    .gap_y_2p5()
                    .px_4()
                    .py_3(),
            )
            .child(
                MeshTile::new()
                    .seed(agent.name)
                    .color(color)
                    .size(MeshTileSize::Lg),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(rems(13.0))
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(request.title),
                            )
                            .child(Badge::new().variant(risk_variant).child(risk_word)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(format!("{} asks. {}", agent.name, request.detail)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(request.waiting),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(allow_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Allow: {}", request.title))
                            .on_click({
                                let on_decide = on_decide.clone();
                                let request = request.clone();
                                move |_| on_decide.call((request.id, Decision::Approved))
                            })
                            .child("Allow"),
                    )
                    .child(
                        Button::new()
                            .look(deny_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .aria_label(format!("Deny: {}", request.title))
                            .on_click(move |_| on_decide.call((request.id, Decision::Denied)))
                            .child("Deny"),
                    ),
            )
    }
}
