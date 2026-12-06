use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{DownloadIcon, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const UPDATE_DURATION_MS: u64 = 2000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn update_label_of(is_updating: bool) -> &'static str {
    if is_updating {
        return "Updating…";
    }
    "Update now"
}

fn glyph_of(is_updating: bool) -> AnyView {
    if is_updating {
        return view! { <LoaderCircleIcon class="animate-spin" /> }.into_any();
    }
    view! { <DownloadIcon /> }.into_any()
}

/// A release notice whose update button turns into a spinner while the
/// update runs. The icon slides to its new place as the label changes
/// width; it slides its position only, where motion's `layout` also eases
/// its width.
#[component]
pub fn Banner12() -> impl IntoView {
    let is_updating = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label_motion = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(false);
    // Effects run after mount, and never on the server. The icon is
    // measured before the page shows the next state, then slides there.
    Effect::new(move |_| {
        let next = is_updating.get();
        let is_drawn = drawn.get_untracked() == next;
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(SHIFT_TRANSITION, reduce);
        drawn.set(next);
    });
    Effect::new(move |_| {
        if !is_updating.get() {
            return;
        }
        let timeout = start_timeout(move || is_updating.set(false), UPDATE_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    let shown = Signal::derive(move || drawn.get());
    let icons = use_swap(shown, |is_updating: &bool| *is_updating);
    let labels = use_swap(shown, |is_updating: &bool| *is_updating);
    let disabled = Signal::derive(move || is_updating.get());
    let start_update = move |_| is_updating.set(true);
    view! {
        <div class="bg-info/10 text-info-foreground hairline-ring ring-info/20 w-full rounded-xl px-4 py-3">
            <div class="flex flex-wrap items-center justify-center gap-x-4 gap-y-2">
                <p class="text-[13px]">
                    <span class="font-medium">"v2.1.0"</span>
                    <span class="mx-2 opacity-60" aria-hidden="true">
                        "•"
                    </span>
                    "New features and improvements available"
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=start_update
                    disabled=disabled
                    focusable_when_disabled=true
                    class="min-w-28"
                >
                    <span class="relative -ms-0.5 flex" node_ref=slide.item()>
                        <For each=move || icons.rows() key=|row| row.key let:row>
                            <IconRow
                                is_updating=row.item
                                presence=row.presence
                                motion=swap_motion
                            />
                        </For>
                    </span>
                    <span class="relative flex">
                        <For each=move || labels.rows() key=|row| row.key let:row>
                            <LabelRow
                                is_updating=row.item
                                presence=row.presence
                                motion=label_motion
                            />
                        </For>
                    </span>
                </Button>
            </div>
        </div>
    }
}

/// The icon of one state, entering and leaving its place.
#[component]
fn IconRow(
    is_updating: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {glyph_of(is_updating)}
        </span>
    }
}

/// The label of one state, entering and leaving its place.
#[component]
fn LabelRow(
    is_updating: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {update_label_of(is_updating)}
        </span>
    }
}
