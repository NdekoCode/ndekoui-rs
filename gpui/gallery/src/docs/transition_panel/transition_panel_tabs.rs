use ndekoui_gpui::motion::{CubicBezier, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::transition_panel::{TransitionPanel, TransitionPanelVariants};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRANSITION: Transition = Transition::tween(0.2, EASE_IN_OUT_STRONG);

const VARIANTS: TransitionPanelVariants = TransitionPanelVariants {
    enter: Target {
        opacity: Some(0.0),
        y: Some(-50.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    center: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(50.0),
        blur: Some(4.0),
        ..Target::NONE
    },
};

#[derive(Clone)]
struct Topic {
    title: &'static str,
    subtitle: &'static str,
    content: &'static str,
}

const ITEMS: [Topic; 3] = [
    Topic {
        title: "Aesthetics",
        subtitle: "Refining visual harmony",
        content: "Learn the principles of motion aesthetics that make an interface feel considered. Balance timing, easing and the flow of motion so every change reads as one gesture.",
    },
    Topic {
        title: "Art",
        subtitle: "Narrative and expression",
        content: "See how motion can tell a short story or set a mood, so digital interactions feel more human and more expressive without getting in the way.",
    },
    Topic {
        title: "Technique",
        subtitle: "Mastering motion tools",
        content: "Practise physics-based animation, 3D transforms and sequencing until they become part of your everyday design and implementation work.",
    },
];

fn tab_variant_of(is_active: bool) -> ButtonVariant {
    if is_active {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

fn topic_panel(index: usize) -> AnyElement {
    let topic = &ITEMS[index];
    div()
        .look(Look::new().py_2())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .mb_2()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(topic.subtitle),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_size(px(13.0)),
                )
                .child(topic.content),
        )
        .into_any_element()
}

pub struct TabsTransitionPanel {
    key: Key,
}

component!(TabsTransitionPanel);
ndekoui_gpui::default_new!(TabsTransitionPanel);

#[allow(dead_code)]
impl TabsTransitionPanel {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TabsTransitionPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_index = use_signal(window, cx, || 0_usize);
        let panel = use_callback(window, cx, topic_panel);

        div()
            .child(div().look(Look::new().mb_4().flex().gap_x_2()).children(
                ITEMS.iter().enumerate().map(|(index, item)| {
                    Button::new()
                        .key(item.title)
                        .size(ButtonSize::Sm)
                        .variant(tab_variant_of(active_index() == index))
                        .aria_pressed(active_index() == index)
                        .on_click(move |_| active_index.set(index))
                        .child(item.title)
                }),
            ))
            .child(
                div().look(Look::new().overflow_hidden()).child(
                    TransitionPanel::new()
                        .active_index(active_index())
                        .transition(TRANSITION)
                        .variants(VARIANTS)
                        .panel(move |event| panel.call(event)),
                ),
            )
    }
}
