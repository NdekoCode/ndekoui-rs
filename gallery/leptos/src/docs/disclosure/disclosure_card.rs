//! A trail card whose panel opens over its picture, which grows and blurs
//! behind it.

use leptos::prelude::*;
use ndekoui_leptos::icons::CompassIcon;
use ndekoui_leptos::motion::{SpringOptions, Target, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::disclosure::{
    Disclosure, DisclosureContent, DisclosureTrigger, DisclosureVariants,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CONTENT_VARIANTS: DisclosureVariants = DisclosureVariants {
    expanded: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    collapsed: Target {
        opacity: Some(0.0),
        y: Some(0.0),
        ..Target::NONE
    },
};

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(26.7, 4.1, 0.2));

const TILE_CLOSED: &str = "filter:blur(0px);transform:none";

const TILE_OPEN: &str = "filter:blur(3px);transform:scale(1.1)";

const TILE_OPEN_STILL: &str = "filter:blur(3px);transform:none";

fn tile_look_of(is_open: bool, should_reduce_motion: bool) -> &'static str {
    if !is_open {
        return TILE_CLOSED;
    }
    if should_reduce_motion {
        return TILE_OPEN_STILL;
    }
    TILE_OPEN
}

#[component]
pub fn DisclosureCard() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let toggle = move || is_open.update(|is_open| *is_open = !*is_open);
    let timing = TRANSITION.css_timing();
    let filter = timing.transition("filter");
    let transform = timing.transition("transform");
    let tile_style = move || {
        let look = tile_look_of(is_open.get(), should_reduce_motion.get());
        format!("{look};transition:{filter},{transform}")
    };

    view! {
        <div class="relative h-[350px] w-[290px] overflow-hidden rounded-xl">
            <div on:click=move |_| toggle()>
                <div
                    role="img"
                    aria-label="Ridge trail at sunrise"
                    class="bg-success/10 pointer-events-none flex h-[350px] w-full items-start gap-3 p-5 select-none"
                    style=tile_style
                >
                    <span class="gem-plate grid size-9 place-items-center rounded-lg [--gem:var(--success)]">
                        <CompassIcon class="size-4" />
                    </span>
                    <span class="flex flex-col">
                        <span class="text-foreground text-sm font-medium">"Vell ridge"</span>
                        <span class="text-muted-foreground text-xs">"2,000 m, day two"</span>
                    </span>
                </div>
            </div>
            <Disclosure
                on_open_change=move |next| is_open.set(next)
                open=is_open
                class="surface-raised absolute right-0 bottom-0 left-0 rounded-xl px-4 pt-2"
                variants=Signal::stored(CONTENT_VARIANTS)
                transition=Signal::stored(TRANSITION)
            >
                <DisclosureTrigger
                    class="text-foreground w-full pb-2 text-left text-sm font-medium"
                    on_click=move |_| toggle()
                >
                    "Fernhill Outdoor Club"
                </DisclosureTrigger>
                <DisclosureContent>
                    <div class="text-muted-foreground flex flex-col pb-4 text-[13px]">
                        <p class="text-foreground">"Spring trail series"</p>
                        <p class="line-clamp-3">
                            "Twelve runners, three days on the Vell ridge at 2,000 metres. The series follows the club through fog, scree and one very long descent, with pacing notes from the coaches after each stage."
                        </p>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            class="mt-3 w-full"
                        >
                            "Read the trail guide"
                        </Button>
                    </div>
                </DisclosureContent>
            </Disclosure>
        </div>
    }
}
