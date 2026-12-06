use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, FolderIcon, LayoutGridIcon, LifeBuoyIcon, UsersIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_row_presence,
    use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};

/// One step of the tour: its words, its glyph and the hue of its plate.
struct OnboardingStep {
    title: &'static str,
    description: &'static str,
    icon: fn() -> AnyView,
    style: &'static str,
}

const STEPS: [OnboardingStep; 4] = [
    OnboardingStep {
        title: "Welcome to your workspace",
        description: "Projects, tasks and docs live side by side here. This tour takes less than a minute.",
        icon: layout_grid_glyph,
        style: "--gem:var(--primary)",
    },
    OnboardingStep {
        title: "Plan with projects",
        description: "Group tasks into projects, give them a due date and see what is late before anyone asks.",
        icon: folder_glyph,
        style: "--gem:var(--info)",
    },
    OnboardingStep {
        title: "Invite your team",
        description: "Teammates join with a link and only see the projects you share with them.",
        icon: users_glyph,
        style: "--gem:var(--success)",
    },
    OnboardingStep {
        title: "Get help at any time",
        description: "Press the question mark key anywhere to see the shortcuts, or write to support from the help menu.",
        icon: life_buoy_glyph,
        style: "--gem:var(--warning)",
    },
];

const STEP_COUNT: usize = STEPS.len();

const LAST_STEP_INDEX: usize = STEP_COUNT - 1;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TRAVEL_TRANSITION: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const GLYPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: GLYPH_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: GLYPH_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const TEXT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: TEXT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: TEXT_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH_PLATE: &str = "gem-plate flex size-14 items-center justify-center rounded-2xl";

const NEXT_ARROW: &str = "-me-1 opacity-60 transition-transform group-hover:translate-x-0.5";

fn layout_grid_glyph() -> AnyView {
    view! { <LayoutGridIcon class="size-7" /> }.into_any()
}

fn folder_glyph() -> AnyView {
    view! { <FolderIcon class="size-7" /> }.into_any()
}

fn users_glyph() -> AnyView {
    view! { <UsersIcon class="size-7" /> }.into_any()
}

fn life_buoy_glyph() -> AnyView {
    view! { <LifeBuoyIcon class="size-7" /> }.into_any()
}

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

fn travel_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    TRAVEL_TRANSITION
}

/// The step after `current`, never past the last one.
fn next_step_of(current: usize) -> usize {
    let next = current + 1;
    next.min(LAST_STEP_INDEX)
}

fn title_of(index: &usize) -> &'static str {
    STEPS[*index].title
}

/// The dot of the current step, travelling to the next one as an element
/// with a `layoutId`.
#[component]
fn StepIndicator(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class="bg-primary absolute inset-0 rounded-full"></span> }
}

/// A short onboarding tour, one step at a time, its glyph and words
/// crossfading while a dot travels along the steps.
#[component]
pub fn Dialog20() -> impl IntoView {
    let indicator = use_travel_group();
    let step_index = RwSignal::new(0_usize);
    let should_reduce_motion = use_prefers_reduced_motion();
    let glyph_motion = Signal::derive(move || glyph_variants_of(should_reduce_motion.get()));
    let text_motion = Signal::derive(move || text_variants_of(should_reduce_motion.get()));
    let travel_transition =
        Signal::derive(move || travel_transition_of(should_reduce_motion.get()));
    let shown = Signal::derive(move || step_index.get());
    let glyphs = use_swap(shown, title_of);
    let titles = use_swap(shown, title_of);
    let descriptions = use_swap(shown, title_of);
    let step_number = move || step_index.get() + 1;
    let is_last_step = move || step_index.get() == LAST_STEP_INDEX;
    let restart_on_open = move |open: bool| {
        if open {
            step_index.set(0);
        }
    };
    let go_to_next_step = move |_| step_index.update(|current| *current = next_step_of(*current));
    let trigger_class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let skip_class = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Lg,
    )]));
    let start_class = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Default,
        ButtonSize::Lg,
    )]));
    let dots = move || {
        let dots = STEPS.iter().enumerate().map(|(index, _)| {
            let is_current = move || step_index.get() == index;
            let indicator_view = move || {
                is_current().then(|| {
                    view! { <StepIndicator travel=indicator transition=travel_transition /> }
                })
            };
            view! {
                <span aria-hidden="true" class="bg-foreground/15 relative size-1.5 rounded-full">
                    {indicator_view}
                </span>
            }
        });
        dots.collect_view()
    };
    view! {
        <Dialog on_open_change=restart_on_open>
            <DialogTrigger class=trigger_class>"Start the tour"</DialogTrigger>
            <DialogContent class="p-1" content_class="gap-0">
                <div class="bg-foreground/[0.03] hairline-ring ring-border flex h-44 items-center justify-center rounded-lg">
                    <For each=move || glyphs.rows() key=|row| row.key let:row>
                        <GlyphRow index=row.item presence=row.presence motion=glyph_motion />
                    </For>
                </div>
                <div class="flex flex-col gap-6 px-4 pt-3 pb-4">
                    <DialogHeader class="pr-0">
                        <DialogTitle class="relative">
                            <For each=move || titles.rows() key=|row| row.key let:row>
                                <TextRow
                                    text=STEPS[row.item].title
                                    presence=row.presence
                                    motion=text_motion
                                />
                            </For>
                        </DialogTitle>
                        <DialogDescription class="relative">
                            <For each=move || descriptions.rows() key=|row| row.key let:row>
                                <TextRow
                                    text=STEPS[row.item].description
                                    presence=row.presence
                                    motion=text_motion
                                />
                            </For>
                        </DialogDescription>
                    </DialogHeader>
                    <div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
                        <div class="flex justify-center gap-1.5 max-sm:order-1">
                            {dots}
                            <span class="sr-only" aria-live="polite">
                                "Step " {step_number} " of " {STEP_COUNT}
                            </span>
                        </div>
                        <DialogFooter>
                            <DialogClose class=skip_class.get_value()>"Skip tour"</DialogClose>
                            <Show when=is_last_step>
                                <DialogClose class=start_class.get_value()>"Get started"</DialogClose>
                            </Show>
                            <Show when=move || !is_last_step()>
                                <Button size=ButtonSize::Lg class="group" on_click=go_to_next_step>
                                    "Next"
                                    <ArrowRightIcon class=NEXT_ARROW />
                                </Button>
                            </Show>
                        </DialogFooter>
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}

/// The glyph of one step on its coloured plate, entering and leaving its
/// place.
#[component]
fn GlyphRow(index: usize, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let step = &STEPS[index];
    let style = move || {
        let lead = step.style;
        let look = presence.style();
        format!("{lead};{look}")
    };
    view! {
        <span aria-hidden="true" style=style class=GLYPH_PLATE node_ref=presence.node()>
            {(step.icon)()}
        </span>
    }
}

/// One step's title or description, entering and leaving its place.
#[component]
fn TextRow(
    text: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}
