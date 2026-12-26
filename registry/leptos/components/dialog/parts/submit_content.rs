use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitIcon {
    Loader,
    Check,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitView {
    pub key: &'static str,
    pub icon: Option<SubmitIcon>,
    pub label: String,
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn icon_rows_of(view: &SubmitView) -> Vec<(&'static str, SubmitIcon)> {
    let Some(icon) = view.icon else {
        return Vec::new();
    };
    vec![(view.key, icon)]
}

#[component]
pub fn SubmitContent(#[prop(into)] view: Signal<SubmitView>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_motion = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let label_motion = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(view.get_untracked());
    Effect::new(move |_| {
        let next = view.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(SHIFT_TRANSITION, reduce);
        drawn.set(next);
    });
    let icon_rows = Signal::derive(move || drawn.with(icon_rows_of));
    let icons = use_presence_list(
        icon_rows,
        |row: &(&'static str, SubmitIcon)| row.0,
        PresenceMode::PopLayout,
    );
    let label = Signal::derive(move || drawn.get());
    let labels = use_swap(label, |view: &SubmitView| view.key);
    view! {
        <For each=move || icons.rows() key=|row| row.key let:row>
            <IconRow icon=row.item.1 presence=row.presence motion=icon_motion />
        </For>
        <span class="relative flex" aria-live="polite" node_ref=slide.item()>
            <For each=move || labels.rows() key=|row| row.key let:row>
                <LabelRow label=row.item.label presence=row.presence motion=label_motion />
            </For>
        </span>
    }
}

#[component]
fn IconRow(
    icon: SubmitIcon,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let glyph = match icon {
        SubmitIcon::Loader => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        SubmitIcon::Check => view! { <CheckIcon /> }.into_any(),
    };
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {glyph}
        </span>
    }
}

#[component]
fn LabelRow(label: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}
