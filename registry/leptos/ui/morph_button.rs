use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// What a morph button is doing: waiting for a press, working on it, or
/// done with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MorphState {
    #[default]
    Idle,
    Busy,
    Done,
}

/// The label a morph button shows in each of its states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MorphLabels {
    /// The label of the idle state: the action, "Publish version".
    pub idle: String,
    /// The label while the work runs: "Publishing".
    pub busy: String,
    /// The label once the work is done: "Published".
    pub done: String,
}

impl MorphLabels {
    /// The labels of the idle, busy and done states.
    pub fn new(idle: impl Into<String>, busy: impl Into<String>, done: impl Into<String>) -> Self {
        Self {
            idle: idle.into(),
            busy: busy.into(),
            done: done.into(),
        }
    }

    /// The label of `state`.
    pub fn of(&self, state: MorphState) -> String {
        let label = match state {
            MorphState::Idle => &self.idle,
            MorphState::Busy => &self.busy,
            MorphState::Done => &self.done,
        };
        label.clone()
    }
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// The leaving glyph or label shrinks and blurs as the next grows in; with
/// reduced motion they only fade.
fn swap_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SWAP
}

/// The icon beside the label: a spinner while busy, a check once done, and
/// the caller's icon, if any, while idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Idle,
    Busy,
    Done,
}

fn glyphs_of(state: MorphState, has_idle_icon: bool) -> Vec<Glyph> {
    match state {
        MorphState::Busy => vec![Glyph::Busy],
        MorphState::Done => vec![Glyph::Done],
        MorphState::Idle => idle_glyphs_of(has_idle_icon),
    }
}

fn idle_glyphs_of(has_idle_icon: bool) -> Vec<Glyph> {
    if has_idle_icon {
        return vec![Glyph::Idle];
    }
    Vec::new()
}

fn glyph_key_of(glyph: &Glyph) -> &'static str {
    match glyph {
        Glyph::Idle => "idle",
        Glyph::Busy => "busy",
        Glyph::Done => "done",
    }
}

fn icon_of(glyph: Glyph, idle_icon: Option<ViewFn>) -> AnyView {
    match glyph {
        Glyph::Busy => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        Glyph::Done => view! { <CheckIcon /> }.into_any(),
        Glyph::Idle => idle_icon_view_of(idle_icon),
    }
}

fn idle_icon_view_of(idle_icon: Option<ViewFn>) -> AnyView {
    let Some(idle_icon) = idle_icon else {
        return ().into_any();
    };
    idle_icon.run()
}

/// While busy or done, the pill keeps its full colour: it is working, not
/// unavailable.
fn busy_class_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "data-disabled:opacity-100 disabled:opacity-100";
    }
    ""
}

/// A button whose label becomes its result: the press starts the work, a
/// spinner and the busy label show while it runs, then a check and the done
/// label. The button keeps focus but takes no press until it is idle again,
/// and its width follows the label.
#[component]
pub fn MorphButton(
    /// Where the work stands.
    #[prop(into)]
    state: Signal<MorphState>,
    /// The label of each state.
    #[prop(into)]
    labels: Signal<MorphLabels>,
    /// The icon beside the idle label.
    #[prop(optional, into)]
    idle_icon: Option<ViewFn>,
    #[prop(into, optional)] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: Signal<ButtonSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] r#type: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
) -> impl IntoView {
    let has_idle_icon = idle_icon.is_some();
    let is_busy = Signal::derive(move || state.get() != MorphState::Idle);
    let is_disabled = Signal::derive(move || {
        let is_disabled_by_caller = disabled.get();
        let is_working = is_busy.get();
        is_disabled_by_caller || is_working
    });
    let classes = Signal::derive(move || {
        let busy_classes = busy_class_of(is_busy.get());
        let caller_classes = class.get().unwrap_or_default();
        cn(&[busy_classes, &caller_classes])
    });
    let glyph_items = Signal::derive(move || glyphs_of(state.get(), has_idle_icon));
    let glyphs = use_presence_list(glyph_items, glyph_key_of, PresenceMode::PopLayout);
    let label = Signal::derive(move || labels.get().of(state.get()));
    let label_rows = use_swap(label, String::clone);

    view! {
        <Button
            variant=variant
            size=size
            r#type=r#type
            disabled=is_disabled
            focusable_when_disabled=true
            class=classes
            nostrip:on_click=on_click
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-1.5"
            >
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <MorphGlyph glyph=row.item idle_icon=idle_icon.clone() presence=row.presence />
                </For>
                <For each=move || label_rows.rows() key=|row| row.key.clone() let:row>
                    <MorphLabel label=row.item presence=row.presence />
                </For>
            </AnimatedSize>
        </Button>
    }
}

/// The glyph of one state, entering and leaving its place.
#[component]
fn MorphGlyph(glyph: Glyph, idle_icon: Option<ViewFn>, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let icon = icon_of(glyph, idle_icon);

    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {icon}
        </span>
    }
}

/// The label of one state, entering and leaving its place.
#[component]
fn MorphLabel(label: String, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);

    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}
