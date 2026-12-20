//! The wordmarks of ndekoui's Infinite slider page, as
//! `app/docs/infinite-slider/infinite-slider-basic.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::infinite_slider::InfiniteSlider;

struct Wordmark {
    name: &'static str,
    marks: &'static [&'static str],
}

const WORDMARKS: [Wordmark; 6] = [
    Wordmark {
        name: "Halden",
        marks: &["size-5 rounded-full bg-current"],
    },
    Wordmark {
        name: "Quillstone",
        marks: &["size-5 rounded-[4px] bg-current"],
    },
    Wordmark {
        name: "Tidewell",
        marks: &[
            "h-5 w-1 rounded-full bg-current",
            "h-5 w-1 rounded-full bg-current",
        ],
    },
    Wordmark {
        name: "Ashgrove",
        marks: &["size-5 rounded-full hairline-ring ring-current"],
    },
    Wordmark {
        name: "Brightmoor",
        marks: &["size-4 rotate-45 rounded-[3px] bg-current"],
    },
    Wordmark {
        name: "Fernhill",
        marks: &["h-5 w-3 rounded-full bg-current"],
    },
];

fn wordmark_view(wordmark: &'static Wordmark) -> impl IntoView {
    let marks = wordmark
        .marks
        .iter()
        .map(|mark| view! { <span class=*mark></span> });

    view! {
        <div class="text-muted-foreground flex h-[120px] items-center gap-2.5 px-4">
            <span aria-hidden="true" class="flex items-center gap-1">
                {marks.collect_view()}
            </span>
            <span class="text-2xl font-semibold">{wordmark.name}</span>
        </div>
    }
}

#[component]
pub fn InfiniteSliderBasic() -> impl IntoView {
    view! {
        <InfiniteSlider gap=24.0 reverse=true>
            {WORDMARKS.iter().map(wordmark_view).collect_view()}
        </InfiniteSlider>
    }
}
