use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::wash::Wash;

use super::canvas_frame::{CARD_BESIDE_FROM_PX, card_place_of};
use super::model::ApprovalStep;
use super::run::Decision;
use super::samples::{SampleId, sample_of};

fn card_look() -> Look {
    let under = card_place_of(false);
    let beside = card_place_of(true);
    Look::new()
        .surface_raised()
        .absolute()
        .flex()
        .w(rems(15.0))
        .origin(0.0, 0.0)
        .using(|look, vars| look.scale(1.0 / vars.number_or("zoom", 1.0)))
        .cursor_default()
        .flex_col()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .p_3()
        .text_left()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .left(px(under.x as f32))
        .top(px(under.y as f32))
        .at_container_named("canvas", px(CARD_BESIDE_FROM_PX as f32), move |look| {
            look.left(px(beside.x as f32)).top(px(beside.y as f32))
        })
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub struct ApprovalCard {
    key: Key,
    step: ApprovalStep,
    sample_id: SampleId,
    workflow_name: String,
    pressed: Option<&'static str>,
    probe: BoxProbe,
    on_decide: EventHandler<Decision>,
}

component!(ApprovalCard);

#[allow(dead_code)]
impl ApprovalCard {
    #[track_caller]
    pub fn new(step: ApprovalStep, sample_id: SampleId, probe: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            step,
            sample_id,
            workflow_name: String::new(),
            pressed: None,
            probe,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn workflow_name(mut self, workflow_name: impl Into<String>) -> Self {
        self.workflow_name = workflow_name.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            sample_id,
            workflow_name,
            pressed,
            probe,
            on_decide,
            ..
        } = self;

        let is_card_focused = use_signal(window, cx, || false);
        let sample = sample_of(sample_id);
        let is_allow_pressed = pressed == Some("allow");
        let decide_from_keys = {
            let is_card_focused = is_card_focused.clone();
            let on_decide = on_decide.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    prevent_default();
                    on_decide.call(Decision::Denied);
                    return;
                }
                let is_enter = key == WebKey::Enter;
                if is_enter && is_card_focused() {
                    prevent_default();
                    on_decide.call(Decision::Approved);
                }
            }
        };
        html::tag()
            .look(card_look())
            .role(Role::Group)
            .tabindex(0)
            .on_pointer_down(|_| stop_propagation())
            .child(probe.probe())
            .on_key_down(decide_from_keys)
            .on_focus({
                let is_card_focused = is_card_focused.clone();
                move |_| is_card_focused.set(true)
            })
            .on_blur(move |_| is_card_focused.set(false))
            .child(Wash::new().color(theme().warning))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(step.name.clone()),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Warning)
                            .child("Waiting on you"),
                    ),
            )
            .when_some(sample.request.as_ref(), |parent, request| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular(),
                                )
                                .child(request.amount),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!("{}, {}", request.order, request.item)),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(Avatar::new().look(Look::new().size_4()).seed(sample.from))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(format!("Asked by {workflow_name}, for {}", sample.from)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_allow_pressed))
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click({
                                let on_decide = on_decide.clone();
                                move |_| on_decide.call(Decision::Approved)
                            })
                            .child("Allow")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_decide.call(Decision::Denied))
                            .child("Deny")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().ml_auto())
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child("Enter allows, Escape denies"),
            )
    }
}
