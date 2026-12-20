//! Three topics behind tabs, each panel dropping in as the last one leaves.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{CubicBezier, Target, Transition};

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

fn topic_panel(index: usize) -> Element {
    let topic = &ITEMS[index];
    rsx! {
        div { class: "py-2",
            h3 { class: "text-foreground mb-2 text-sm font-medium", {topic.subtitle} }
            p { class: "text-muted-foreground text-[13px]", {topic.content} }
        }
    }
}

#[component]
pub fn TabsTransitionPanel() -> Element {
    let mut active_index = use_signal(|| 0_usize);
    let panel = use_callback(topic_panel);

    rsx! {
        div {
            div { class: "mb-4 flex space-x-2",
                for (index, item) in ITEMS.iter().enumerate() {
                    Button {
                        key: "{item.title}",
                        size: ButtonSize::Sm,
                        variant: tab_variant_of(active_index() == index),
                        aria_pressed: (active_index() == index).to_string(),
                        onclick: move |_| active_index.set(index),
                        {item.title}
                    }
                }
            }
            div { class: "overflow-hidden",
                TransitionPanel {
                    active_index: active_index(),
                    transition: TRANSITION,
                    variants: VARIANTS,
                    panel,
                }
            }
        }
    }
}
