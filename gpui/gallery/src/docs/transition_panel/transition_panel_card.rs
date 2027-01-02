use ndekoui_gpui::motion::{
    CubicBezier, Length, MeasuredSize, SpringOptions, Target, Transition, use_measured_size,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::transition_panel::{TransitionPanel, TransitionPanelVariants};
use crate::components::ui::button::{Button, ButtonVariant};

const PANEL_WIDTH: f64 = 364.0;

const SLIDE: Transition = Transition::Spring(SpringOptions::physical(300.0, 30.0, 1.0));

const FADE: Transition = Transition::tween(0.2, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

#[derive(Clone)]
struct Feature {
    title: &'static str,
    description: &'static str,
}

const FEATURES: [Feature; 4] = [
    Feature {
        title: "Brand",
        description: "Develop a distinctive brand identity with tailored logos and guidelines to ensure consistent messaging across all platforms.",
    },
    Feature {
        title: "Product",
        description: "Design and refine products that excel in user experience, meeting needs effectively and creating memorable interactions. We specialize in web applications.",
    },
    Feature {
        title: "Website",
        description: "Create impactful websites that combine beautiful aesthetics with functional design, ensuring a superior online presence.",
    },
    Feature {
        title: "Design System",
        description: "Develop a design system that unifies your brand identity, ensuring consistency across all platforms and products.",
    },
];

const LAST_INDEX: usize = FEATURES.len() - 1;

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Forward,
    Back,
}

fn enter_offset_of(direction: Direction) -> f64 {
    match direction {
        Direction::Forward => PANEL_WIDTH,
        Direction::Back => -PANEL_WIDTH,
    }
}

fn panel_height_of(measured: Option<MeasuredSize>) -> Length {
    let Some(size) = measured else {
        return Length::Auto;
    };
    Length::Px(size.height)
}

fn next_label_of(is_last: bool) -> &'static str {
    if is_last {
        return "Close";
    }
    "Next"
}

fn variants_of(direction: Direction, height: Length) -> TransitionPanelVariants {
    let enter_offset = enter_offset_of(direction);
    TransitionPanelVariants {
        enter: Target {
            x: Some(enter_offset),
            opacity: Some(0.0),
            height: Some(height),
            ..Target::NONE
        },
        center: Target {
            x: Some(0.0),
            opacity: Some(1.0),
            opacity_transition: Some(FADE),
            height: Some(Length::Auto),
            ..Target::NONE
        },
        exit: Target {
            x: Some(-enter_offset),
            opacity: Some(0.0),
            opacity_transition: Some(FADE),
            ..Target::NONE
        },
    }
}

pub struct TransitionPanelCard {
    key: Key,
}

component!(TransitionPanelCard);
ndekoui_gpui::default_new!(TransitionPanelCard);

#[allow(dead_code)]
impl TransitionPanelCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TransitionPanelCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_index = use_signal(window, cx, || 0_usize);
        let direction = use_signal(window, cx, || Direction::Forward);
        let content = use_measured_size(window, cx);
        let is_first = active_index() == 0;
        let is_last = active_index() == LAST_INDEX;
        let height = panel_height_of(content.size());
        let variants = variants_of(direction(), height);
        let go_back = move |_| {
            direction.set(Direction::Back);
            *active_index.write() -= 1;
        };
        let go_forward = move |_| {
            if is_last {
                return;
            }
            direction.set(Direction::Forward);
            *active_index.write() += 1;
        };
        let feature_panel = use_callback(window, cx, move |index: usize| {
            let feature = &FEATURES[index];
            div()
                .look(Look::new().px_4().pt_4())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .mb_0p5()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(feature.title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child(feature.description),
                )
                .child(content.probe())
                .into_any_element()
        });

        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .bg(theme().card)
                    .w(px(364.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                TransitionPanel::new()
                    .active_index(active_index())
                    .variants(variants)
                    .transition(SLIDE)
                    .panel(move |event| feature_panel.call(event)),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_between().p_4())
                    .map(|parent| {
                        if is_first {
                            return parent.child(div());
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(go_back)
                                .child("Previous"),
                        )
                    })
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(go_forward)
                            .child(next_label_of(is_last)),
                    ),
            )
    }
}
