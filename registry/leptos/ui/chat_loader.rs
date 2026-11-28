// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::spinner::Spinner;

/// The size of a loader.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoaderSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// The look of a loader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoaderVariant {
    #[default]
    Spinner,
    Dots,
    Pulse,
    Bars,
    Text,
}

const DEFAULT_LABEL: &str = "Thinking";

/// One breath, in seconds.
const BREATH_SECONDS: f64 = 1.2;
const SLOW_BREATH_SECONDS: f64 = 2.0;
const STAGGER_SECONDS: f64 = 0.16;

const PARTS: [usize; 3] = [0, 1, 2];
const BAR_PARTS: [usize; 4] = [0, 1, 2, 3];

/// The look a dot has before it breathes, as motion's `initial` writes it.
const DOT_INITIAL_STYLE: &str = "opacity:0.3";
/// The look the text has before it breathes.
const TEXT_INITIAL_STYLE: &str = "opacity:1";

fn breath(index: usize) -> LoopTiming {
    let position = index as f64;
    let delay = position * STAGGER_SECONDS;
    LoopTiming {
        duration: BREATH_SECONDS,
        ease: EASE_IN_OUT,
        delay,
    }
}

fn spinner_size(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "[&_svg]:size-3.5",
        LoaderSize::Md => "[&_svg]:size-4",
        LoaderSize::Lg => "[&_svg]:size-5",
    }
}

fn dot_size(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "size-1",
        LoaderSize::Md => "size-1.5",
        LoaderSize::Lg => "size-2",
    }
}

fn box_height(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "h-4",
        LoaderSize::Md => "h-5",
        LoaderSize::Lg => "h-6",
    }
}

fn pulse_size(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "size-2",
        LoaderSize::Md => "size-2.5",
        LoaderSize::Lg => "size-3",
    }
}

fn bar_width(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "w-0.5",
        LoaderSize::Md => "w-[3px]",
        LoaderSize::Lg => "w-1",
    }
}

fn text_size(size: LoaderSize) -> &'static str {
    match size {
        LoaderSize::Sm => "text-xs",
        LoaderSize::Md => "text-[13px]",
        LoaderSize::Lg => "text-sm",
    }
}

fn label_of(label: MaybeProp<String>) -> String {
    let label = label.get();
    label.unwrap_or_else(|| DEFAULT_LABEL.to_string())
}

fn caller_class_of(class: MaybeProp<String>) -> String {
    let class = class.get();
    class.unwrap_or_default()
}

fn dot_plan(index: usize) -> KeyframeLoop {
    let values = [LoopValue::Opacity(vec![0.3, 1.0, 0.3])];
    KeyframeLoop::new(&values, breath(index))
}

fn pulse_plan(should_reduce_motion: bool) -> KeyframeLoop {
    let opacity = LoopValue::Opacity(vec![0.45, 1.0, 0.45]);
    if should_reduce_motion {
        return KeyframeLoop::new(&[opacity], breath(0));
    }
    let scale = LoopValue::Scale(vec![0.85, 1.0, 0.85]);
    KeyframeLoop::new(&[opacity, scale], breath(0))
}

fn bar_plan(index: usize, should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        let opacity = LoopValue::Opacity(vec![0.35, 1.0, 0.35]);
        return KeyframeLoop::new(&[opacity], breath(index));
    }
    let scale_y = LoopValue::ScaleY(vec![0.4, 1.0, 0.4]);
    let opacity = LoopValue::Opacity(vec![0.5, 1.0, 0.5]);
    KeyframeLoop::new(&[scale_y, opacity], breath(index))
}

fn text_plan(should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        return KeyframeLoop::still();
    }
    let values = [LoopValue::Opacity(vec![1.0, 0.45, 1.0])];
    let timing = LoopTiming {
        duration: SLOW_BREATH_SECONDS,
        ease: EASE_IN_OUT,
        delay: 0.0,
    };
    KeyframeLoop::new(&values, timing)
}

/// The text's inline style: none under reduced motion, where it does not
/// breathe.
fn text_style_of(should_reduce_motion: bool) -> Option<&'static str> {
    if should_reduce_motion {
        return None;
    }
    Some(TEXT_INITIAL_STYLE)
}

/// One hidden part of a loader that loops through `plan`.
#[component]
fn LoopedPart(
    class: String,
    plan: Signal<KeyframeLoop>,
    #[prop(optional)] style: Option<&'static str>,
) -> impl IntoView {
    let looped = use_keyframe_loop(plan);
    view! { <span aria-hidden="true" class=class style=style node_ref=looped></span> }
}

/// The registry's spinner, sized for the loader.
#[component]
pub fn SpinnerLoader(
    #[prop(optional)] size: LoaderSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers hear, `Thinking` by default.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let label = Signal::derive(move || label_of(label));
    let classes = Signal::derive(move || {
        let caller_classes = caller_class_of(class);
        let classes = cn(&[spinner_size(size), &caller_classes]);
        Some(classes)
    });

    view! { <Spinner label=label class=classes /> }
}

/// Three dots that breathe one after another. Opacity only, so it keeps
/// breathing under reduced motion like a spinner keeps turning.
#[component]
pub fn DotsLoader(
    #[prop(optional)] size: LoaderSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers hear, `Thinking` by default.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let label = move || label_of(label);
    let classes = move || {
        let caller_classes = caller_class_of(class);
        cn(&[
            "inline-flex items-center gap-1",
            box_height(size),
            &caller_classes,
        ])
    };
    let dot_classes = cn(&["bg-muted-foreground rounded-full", dot_size(size)]);
    let dots = PARTS.map(|index| {
        let plan = Signal::stored(dot_plan(index));
        let class = dot_classes.clone();
        view! { <LoopedPart class=class plan=plan style=DOT_INITIAL_STYLE /> }
    });

    view! {
        <span role="status" aria-label=label class=classes>
            {dots}
        </span>
    }
}

/// One dot that breathes and swells, or only breathes under reduced
/// motion.
#[component]
pub fn PulseDotLoader(
    #[prop(optional)] size: LoaderSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers hear, `Thinking` by default.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let plan = Signal::derive(move || pulse_plan(should_reduce_motion.get()));
    let label = move || label_of(label);
    let classes = move || {
        let caller_classes = caller_class_of(class);
        cn(&[
            "inline-flex items-center",
            box_height(size),
            &caller_classes,
        ])
    };
    let dot_classes = cn(&["bg-primary rounded-full", pulse_size(size)]);

    view! {
        <span role="status" aria-label=label class=classes>
            <LoopedPart class=dot_classes plan=plan />
        </span>
    }
}

/// Four bars that rise one after another, or only breathe under reduced
/// motion.
#[component]
pub fn BarsLoader(
    #[prop(optional)] size: LoaderSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers hear, `Thinking` by default.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label = move || label_of(label);
    let classes = move || {
        let caller_classes = caller_class_of(class);
        cn(&[
            "inline-flex items-center gap-0.5",
            box_height(size),
            &caller_classes,
        ])
    };
    let bar_classes = cn(&["bg-muted-foreground h-full rounded-full", bar_width(size)]);
    let bars = BAR_PARTS.map(|index| {
        let plan = Signal::derive(move || bar_plan(index, should_reduce_motion.get()));
        let class = bar_classes.clone();
        view! { <LoopedPart class=class plan=plan /> }
    });

    view! {
        <span role="status" aria-label=label class=classes>
            {bars}
        </span>
    }
}

/// A word that breathes, and holds still under reduced motion.
#[component]
pub fn TextLoader(
    #[prop(optional)] size: LoaderSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The word, `Thinking` by default.
    #[prop(into, optional)]
    text: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let plan = Signal::derive(move || text_plan(should_reduce_motion.get()));
    let looped = use_keyframe_loop(plan);
    let style = move || text_style_of(should_reduce_motion.get());
    let text = move || label_of(text);
    let classes = move || {
        let caller_classes = caller_class_of(class);
        cn(&[
            "text-muted-foreground inline-block font-medium",
            text_size(size),
            &caller_classes,
        ])
    };

    view! {
        <span role="status" class=classes style=style node_ref=looped>
            {text}
        </span>
    }
}

/// A loader in one of its looks: a spinner by default.
#[component]
pub fn Loader(
    #[prop(optional)] variant: LoaderVariant,
    #[prop(optional)] size: LoaderSize,
    /// The visible word of the `Text` variant, and the accessible name of
    /// the others.
    #[prop(into, optional)]
    text: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    match variant {
        LoaderVariant::Dots => view! { <DotsLoader size=size label=text class=class /> }.into_any(),
        LoaderVariant::Pulse => {
            view! { <PulseDotLoader size=size label=text class=class /> }.into_any()
        }
        LoaderVariant::Bars => view! { <BarsLoader size=size label=text class=class /> }.into_any(),
        LoaderVariant::Text => view! { <TextLoader size=size text=text class=class /> }.into_any(),
        LoaderVariant::Spinner => {
            view! { <SpinnerLoader size=size label=text class=class /> }.into_any()
        }
    }
}
