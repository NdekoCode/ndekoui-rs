//! `app/docs/text-loop/text-loop-on-index.tsx` of ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::HeadphonesIcon;
use ndekoui_leptos::motion::{SpringOptions, Target, Transition};

use crate::components::core::text_loop::{TextLoop, TextLoopVariants};

const SPRING: Transition = Transition::Spring(SpringOptions::physical(150.0, 19.0, 1.2));

/// The looks around the first item, which comes from below.
const FROM_BELOW: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        css: &[("transform", "translateY(20px) rotateX(90deg)")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        css: &[("transform", "translateY(20px) rotateX(90deg)")],
        ..Target::NONE
    },
};

/// The looks around the second item, which comes from above.
const FROM_ABOVE: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        css: &[("transform", "translateY(-20px) rotateX(-90deg)")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        css: &[("transform", "translateY(-20px) rotateX(-90deg)")],
        ..Target::NONE
    },
};

fn variants_of(index: usize) -> TextLoopVariants {
    if index == 0 {
        return FROM_BELOW;
    }
    FROM_ABOVE
}

#[component]
pub fn TextLoopOnIndexChange() -> impl IntoView {
    let variants = RwSignal::new(FROM_BELOW);
    let items = vec![
        ViewFn::from(|| {
            view! {
                <span>
                    <HeadphonesIcon class="mr-1 inline-block size-3" />
                    "Morning tide・The Harbor Lane Trio"
                </span>
            }
        }),
        ViewFn::from(|| view! { <span>"La Trinité, Martinique"</span> }),
    ];
    let turn = move |index: usize| variants.set(variants_of(index));

    view! {
        <TextLoop
            items=items
            class="text-foreground text-sm"
            transition=SPRING
            interval=2.5
            on_index_change=turn
            variants=variants
        />
    }
}
