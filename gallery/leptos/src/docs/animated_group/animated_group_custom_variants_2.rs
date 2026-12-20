//! The falling wordmarks of ndekoui's Animated Group page, as
//! `app/docs/animated-group/animated-group-custom-variants-2.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::motion::Transition;

use crate::components::core::animated_group::{
    AnimatedGroup, AnimatedGroupLook, AnimatedGroupVariant, AnimatedGroupVariants,
};

struct Wordmark {
    name: &'static str,
    mark: &'static str,
    /// Whether the mark is drawn twice, side by side.
    is_doubled: bool,
}

const WORDMARKS: [Wordmark; 4] = [
    Wordmark {
        name: "Halden",
        mark: "size-4 rounded-full bg-current",
        is_doubled: false,
    },
    Wordmark {
        name: "Quillstone",
        mark: "size-4 rounded-[3px] bg-current",
        is_doubled: false,
    },
    Wordmark {
        name: "Tidewell",
        mark: "h-4 w-[3px] rounded-full bg-current",
        is_doubled: true,
    },
    Wordmark {
        name: "Ashgrove",
        mark: "size-4 rounded-full hairline-ring ring-current",
        is_doubled: false,
    },
];

const FALL: AnimatedGroupVariants = AnimatedGroupVariants {
    container: Some(AnimatedGroupVariant::NONE),
    item: Some(AnimatedGroupVariant {
        hidden: AnimatedGroupLook {
            opacity: Some(0.0),
            blur: Some(12.0),
            y: Some(-60.0),
            rotate_x: Some(90.0),
            ..AnimatedGroupLook::NONE
        },
        visible: AnimatedGroupLook {
            opacity: Some(1.0),
            blur: Some(0.0),
            y: Some(0.0),
            rotate_x: Some(0.0),
            ..AnimatedGroupLook::NONE
        },
        transition: Some(Transition::spring(1.0, 0.3)),
    }),
    stagger_children: Some(0.05),
};

fn wordmark_view(wordmark: &Wordmark) -> AnyView {
    let mark = wordmark.mark;
    let second_mark = wordmark
        .is_doubled
        .then(|| view! { <span class=mark></span> });
    view! {
        <div class="text-muted-foreground flex items-center justify-center gap-2">
            <span aria-hidden="true" class="flex items-center gap-[3px]">
                <span class=mark></span>
                {second_mark}
            </span>
            <span class="text-lg font-semibold">{wordmark.name}</span>
        </div>
    }
    .into_any()
}

#[component]
pub fn AnimatedGroupCustomVariants2() -> impl IntoView {
    let wordmarks: Vec<AnyView> = WORDMARKS.iter().map(wordmark_view).collect();
    view! {
        <AnimatedGroup
            class="grid h-full grid-cols-2 gap-8 p-12 md:grid-cols-3 lg:grid-cols-4"
            variants=FALL
            items=wordmarks
        />
    }
}
