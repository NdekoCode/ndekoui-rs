use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BoxIcon, BrushIcon, CodeIcon, MapPinIcon, UsersIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::seeded::{hash_of, picked_from};

use super::data::{TopicId, topic_of};

struct Placement {
    gem: &'static str,
    near: &'static str,
    far: &'static str,
}

/// A post always lands on the same placement, so its cover never changes between visits.
const PLACEMENTS: &[Placement] = &[
    Placement {
        gem: "left-[24%] top-[52%]",
        near: "left-[40%] top-[30%]",
        far: "left-[54%] top-[66%]",
    },
    Placement {
        gem: "left-1/2 top-[46%]",
        near: "left-[30%] top-[66%]",
        far: "left-[70%] top-[28%]",
    },
    Placement {
        gem: "left-[72%] top-[52%]",
        near: "left-[54%] top-[28%]",
        far: "left-[38%] top-[66%]",
    },
];

const PLATE: &str = "absolute -translate-x-1/2 -translate-y-1/2";

const GHOST: &str = "bg-[color-mix(in_oklab,var(--topic)_10%,transparent)] shadow-[inset_0_0_0_1px_color-mix(in_oklab,var(--topic)_30%,transparent)]";

const GEM: &str = "gem-plate flex items-center justify-center";

const FRAME: &str = "relative isolate w-full overflow-hidden";

const MASK: &str = "linear-gradient(to left, black, transparent 75%)";

const HATCH_PERCENT: f64 = 14.0;

struct SizeClass {
    frame: &'static str,
    gem: &'static str,
    ghost: &'static str,
}

const CARD_SIZE: SizeClass = SizeClass {
    frame: "aspect-[16/9] rounded-lg",
    gem: "size-12 rounded-[14px] [&_svg]:size-6",
    ghost: "size-9 rounded-[11px]",
};

const FEATURED_SIZE: SizeClass = SizeClass {
    frame: "aspect-[16/9] rounded-xl @3xl:aspect-auto @3xl:h-full",
    gem: "size-16 rounded-[18px] [&_svg]:size-8",
    ghost: "size-12 rounded-[14px]",
};

#[derive(Clone, Copy, Default)]
pub enum CoverSize {
    #[default]
    Card,
    Featured,
}

const fn size_class_of(size: CoverSize) -> SizeClass {
    match size {
        CoverSize::Card => CARD_SIZE,
        CoverSize::Featured => FEATURED_SIZE,
    }
}

fn glyph_of(topic: TopicId) -> AnyView {
    match topic {
        TopicId::Engineering => view! { <CodeIcon /> }.into_any(),
        TopicId::Product => view! { <BoxIcon /> }.into_any(),
        TopicId::Design => view! { <BrushIcon /> }.into_any(),
        TopicId::Field => view! { <MapPinIcon /> }.into_any(),
        TopicId::Company => view! { <UsersIcon /> }.into_any(),
    }
}

/// The cover of a post: its topic's glyph on a plate in the topic's colour, with two ghost plates
/// placed from the post's id.
#[component]
pub fn Cover(
    topic: TopicId,
    seed: &'static str,
    #[prop(optional)] size: CoverSize,
) -> impl IntoView {
    let series = topic_of(topic).series;
    let color = series_color_of(series);
    let hash = hash_of(seed);
    let picked = picked_from(PLACEMENTS, hash, 0);
    let placement = picked.unwrap_or(&PLACEMENTS[0]);
    let size_class = size_class_of(size);
    let hatch = hatch_of("var(--topic)", HATCH_PERCENT);
    let cover_style = format!(
        "--topic:{color};background-color:color-mix(in oklab, var(--topic) 9%, var(--card))"
    );
    let hatch_style = format!("background-image:{hatch};mask-image:{MASK}");
    let gem_style = format!("--gem:{color}");
    let frame_class = cn(&[FRAME, size_class.frame]);
    let far_class = cn(&[PLATE, GHOST, size_class.ghost, placement.far]);
    let near_class = cn(&[PLATE, GHOST, size_class.ghost, placement.near]);
    let gem_class = cn(&[PLATE, GEM, size_class.gem, placement.gem]);
    view! {
        <div aria-hidden="true" style=cover_style class=frame_class>
            <span style=hatch_style class="absolute inset-0"></span>
            <span class=far_class></span>
            <span class=near_class></span>
            <span style=gem_style class=gem_class>
                {glyph_of(topic)}
            </span>
        </div>
    }
}
