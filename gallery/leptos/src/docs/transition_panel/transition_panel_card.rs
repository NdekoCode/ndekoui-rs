//! Four features in a card, sliding by the way the reader goes while the
//! card follows their height.

use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, MeasuredSize, SpringOptions, Target, Transition, use_measured_size,
};

use crate::components::core::transition_panel::{TransitionPanel, TransitionPanelVariants};
use crate::components::ui::button::{Button, ButtonVariant};

const PANEL_WIDTH: f64 = 364.0;

const SLIDE: Transition = Transition::Spring(SpringOptions::physical(300.0, 30.0, 1.0));

const FADE: Transition = Transition::tween(0.2, CubicBezier::new(0.42, 0.0, 0.58, 1.0));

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

/// The way the reader goes through the features.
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
            css: &[("z-index", "1")],
            ..Target::NONE
        },
        exit: Target {
            x: Some(-enter_offset),
            opacity: Some(0.0),
            opacity_transition: Some(FADE),
            css: &[("z-index", "0")],
            ..Target::NONE
        },
    }
}

#[component]
pub fn TransitionPanelCard() -> impl IntoView {
    let active_index = RwSignal::new(0_usize);
    let direction = RwSignal::new(Direction::Forward);
    let content = use_measured_size();
    let is_first = Memo::new(move |_| active_index.get() == 0);
    let is_last = Memo::new(move |_| active_index.get() == LAST_INDEX);
    let variants = Signal::derive(move || {
        let height = panel_height_of(content.size());
        variants_of(direction.get(), height)
    });
    let go_back = move |_| {
        direction.set(Direction::Back);
        active_index.update(|index| *index -= 1);
    };
    let go_forward = move |_| {
        if is_last.get_untracked() {
            return;
        }
        direction.set(Direction::Forward);
        active_index.update(|index| *index += 1);
    };
    let feature_panel = move |index: usize| {
        let feature = &FEATURES[index];
        view! {
            <div class="px-4 pt-4" node_ref=content.node()>
                <h3 class="text-foreground mb-0.5 text-sm font-medium">{feature.title}</h3>
                <p class="text-muted-foreground text-[13px]">{feature.description}</p>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="hairline-ring ring-border bg-card w-[364px] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <TransitionPanel
                active_index=active_index
                variants=variants
                transition=Signal::stored(SLIDE)
                panel=feature_panel
            />
            <div class="flex justify-between p-4">
                <Show when=move || !is_first.get() fallback=|| view! { <div></div> }>
                    <Button variant=ButtonVariant::Outline on_click=go_back>
                        "Previous"
                    </Button>
                </Show>
                <Button variant=ButtonVariant::Outline on_click=go_forward>
                    {move || next_label_of(is_last.get())}
                </Button>
            </div>
        </div>
    }
}
