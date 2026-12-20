//! Three topics behind tabs, each panel dropping in as the last one leaves.

use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, Target, Transition};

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

fn topic_panel(index: usize) -> AnyView {
    let topic = &ITEMS[index];
    view! {
        <div class="py-2">
            <h3 class="text-foreground mb-2 text-sm font-medium">{topic.subtitle}</h3>
            <p class="text-muted-foreground text-[13px]">{topic.content}</p>
        </div>
    }
    .into_any()
}

#[component]
pub fn TabsTransitionPanel() -> impl IntoView {
    let active_index = RwSignal::new(0_usize);
    let tabs = ITEMS.iter().enumerate().map(|(index, item)| {
        let is_active = Signal::derive(move || active_index.get() == index);
        view! {
            <Button
                size=ButtonSize::Sm
                variant=Signal::derive(move || tab_variant_of(is_active.get()))
                attr:aria-pressed=move || is_active.get().to_string()
                on_click=move |_| active_index.set(index)
            >
                {item.title}
            </Button>
        }
    });

    view! {
        <div>
            <div class="mb-4 flex space-x-2">{tabs.collect_view()}</div>
            <div class="overflow-hidden">
                <TransitionPanel
                    active_index=active_index
                    transition=Signal::stored(TRANSITION)
                    variants=Signal::stored(VARIANTS)
                    panel=topic_panel
                />
            </div>
        </div>
    }
}
