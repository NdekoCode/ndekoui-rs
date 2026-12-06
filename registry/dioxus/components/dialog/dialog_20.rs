use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, FolderIcon, LayoutGridIcon, LifeBuoyIcon, UsersIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_row_presence,
    use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};

/// One step of the tour: its words, its glyph and the hue of its plate.
struct OnboardingStep {
    title: &'static str,
    description: &'static str,
    icon: fn() -> Element,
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

fn layout_grid_glyph() -> Element {
    rsx! {
        LayoutGridIcon { class: "size-7" }
    }
}

fn folder_glyph() -> Element {
    rsx! {
        FolderIcon { class: "size-7" }
    }
}

fn users_glyph() -> Element {
    rsx! {
        UsersIcon { class: "size-7" }
    }
}

fn life_buoy_glyph() -> Element {
    rsx! {
        LifeBuoyIcon { class: "size-7" }
    }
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
fn StepIndicator(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: "bg-primary absolute inset-0 rounded-full",
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// A short onboarding tour, one step at a time, its glyph and words
/// crossfading while a dot travels along the steps.
#[component]
pub fn Dialog20() -> Element {
    let indicator = use_travel_group();
    let mut step_index = use_signal(|| 0_usize);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let glyph_motion = glyph_variants_of(reduce);
    let text_motion = text_variants_of(reduce);
    let travel_transition = travel_transition_of(reduce);
    let current = step_index();
    let glyphs = use_swap(&current, title_of);
    let titles = use_swap(&current, title_of);
    let descriptions = use_swap(&current, title_of);
    let glyph_rows = glyphs.rows();
    let title_rows = titles.rows();
    let description_rows = descriptions.rows();
    let step_number = current + 1;
    let is_last_step = current == LAST_STEP_INDEX;
    let restart_on_open = move |open: bool| {
        if open {
            step_index.set(0);
        }
    };
    let go_to_next_step = move |_| {
        let next = next_step_of(step_index());
        step_index.set(next);
    };
    let trigger_class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let skip_class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Lg)]);
    let start_class = cn(&[&button_variants(ButtonVariant::Default, ButtonSize::Lg)]);
    rsx! {
        Dialog { on_open_change: restart_on_open,
            DialogTrigger { class: trigger_class, "Start the tour" }
            DialogContent { class: "p-1", content_class: "gap-0",
                div { class: "bg-foreground/[0.03] hairline-ring ring-border flex h-44 items-center justify-center rounded-lg",
                    for row in glyph_rows {
                        GlyphRow {
                            key: "{row.key}",
                            index: row.item,
                            presence: row.presence,
                            motion: glyph_motion,
                        }
                    }
                }
                div { class: "flex flex-col gap-6 px-4 pt-3 pb-4",
                    DialogHeader { class: "pr-0",
                        DialogTitle { class: "relative",
                            for row in title_rows {
                                TextRow {
                                    key: "{row.key}",
                                    text: STEPS[row.item].title,
                                    presence: row.presence,
                                    motion: text_motion,
                                }
                            }
                        }
                        DialogDescription { class: "relative",
                            for row in description_rows {
                                TextRow {
                                    key: "{row.key}",
                                    text: STEPS[row.item].description,
                                    presence: row.presence,
                                    motion: text_motion,
                                }
                            }
                        }
                    }
                    div { class: "flex flex-col justify-between gap-4 sm:flex-row sm:items-center",
                        div { class: "flex justify-center gap-1.5 max-sm:order-1",
                            for (index, step) in STEPS.iter().enumerate() {
                                span {
                                    key: "{step.title}",
                                    aria_hidden: "true",
                                    class: "bg-foreground/15 relative size-1.5 rounded-full",
                                    if index == current {
                                        StepIndicator {
                                            travel: indicator,
                                            transition: travel_transition,
                                        }
                                    }
                                }
                            }
                            span { class: "sr-only", aria_live: "polite",
                                "Step "
                                "{step_number}"
                                " of "
                                "{STEP_COUNT}"
                            }
                        }
                        DialogFooter {
                            DialogClose { class: skip_class, "Skip tour" }
                            if is_last_step {
                                DialogClose { class: start_class, "Get started" }
                            }
                            if !is_last_step {
                                Button {
                                    size: ButtonSize::Lg,
                                    class: "group",
                                    onclick: go_to_next_step,
                                    "Next"
                                    ArrowRightIcon { class: NEXT_ARROW }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The glyph of one step on its coloured plate, entering and leaving its
/// place.
#[component]
fn GlyphRow(index: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let step = &STEPS[index];
    let lead = step.style;
    let look = presence.style();
    let style = format!("{lead};{look}");
    rsx! {
        span {
            aria_hidden: "true",
            style,
            class: GLYPH_PLATE,
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {(step.icon)()}
        }
    }
}

/// One step's title or description, entering and leaving its place.
#[component]
fn TextRow(text: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}
