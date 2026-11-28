// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn label_of(label: Option<String>) -> String {
    label.unwrap_or_else(|| DEFAULT_LABEL.to_string())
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
fn LoopedPart(class: String, plan: KeyframeLoop, style: Option<&'static str>) -> Element {
    let looped = use_keyframe_loop(&plan);

    rsx! {
        span {
            "aria-hidden": "true",
            class,
            style,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
        }
    }
}

/// The registry's spinner, sized for the loader.
#[component]
pub fn SpinnerLoader(
    #[props(default)] size: LoaderSize,
    #[props(into)] class: Option<String>,
    /// What screen readers hear, `Thinking` by default.
    #[props(into)]
    label: Option<String>,
) -> Element {
    let label = label_of(label);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[spinner_size(size), &caller_classes]);

    rsx! {
        Spinner { label, class: classes }
    }
}

/// Three dots that breathe one after another. Opacity only, so it keeps
/// breathing under reduced motion like a spinner keeps turning.
#[component]
pub fn DotsLoader(
    #[props(default)] size: LoaderSize,
    #[props(into)] class: Option<String>,
    /// What screen readers hear, `Thinking` by default.
    #[props(into)]
    label: Option<String>,
) -> Element {
    let label = label_of(label);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "inline-flex items-center gap-1",
        box_height(size),
        &caller_classes,
    ]);
    let dot_classes = cn(&["bg-muted-foreground rounded-full", dot_size(size)]);

    rsx! {
        span { role: "status", "aria-label": label, class: classes,
            for index in PARTS {
                LoopedPart {
                    key: "{index}",
                    class: dot_classes.clone(),
                    plan: dot_plan(index),
                    style: DOT_INITIAL_STYLE,
                }
            }
        }
    }
}

/// One dot that breathes and swells, or only breathes under reduced
/// motion.
#[component]
pub fn PulseDotLoader(
    #[props(default)] size: LoaderSize,
    #[props(into)] class: Option<String>,
    /// What screen readers hear, `Thinking` by default.
    #[props(into)]
    label: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let plan = pulse_plan(should_reduce_motion());
    let label = label_of(label);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "inline-flex items-center",
        box_height(size),
        &caller_classes,
    ]);
    let dot_classes = cn(&["bg-primary rounded-full", pulse_size(size)]);

    rsx! {
        span { role: "status", "aria-label": label, class: classes,
            LoopedPart { class: dot_classes, plan }
        }
    }
}

/// Four bars that rise one after another, or only breathe under reduced
/// motion.
#[component]
pub fn BarsLoader(
    #[props(default)] size: LoaderSize,
    #[props(into)] class: Option<String>,
    /// What screen readers hear, `Thinking` by default.
    #[props(into)]
    label: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = should_reduce_motion();
    let label = label_of(label);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "inline-flex items-center gap-0.5",
        box_height(size),
        &caller_classes,
    ]);
    let bar_classes = cn(&["bg-muted-foreground h-full rounded-full", bar_width(size)]);

    rsx! {
        span { role: "status", "aria-label": label, class: classes,
            for index in BAR_PARTS {
                LoopedPart {
                    key: "{index}",
                    class: bar_classes.clone(),
                    plan: bar_plan(index, reduces),
                }
            }
        }
    }
}

/// A word that breathes, and holds still under reduced motion.
#[component]
pub fn TextLoader(
    #[props(default)] size: LoaderSize,
    #[props(into)] class: Option<String>,
    /// The word, `Thinking` by default.
    #[props(into)]
    text: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = should_reduce_motion();
    let plan = text_plan(reduces);
    let looped = use_keyframe_loop(&plan);
    let style = text_style_of(reduces);
    let text = label_of(text);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "text-muted-foreground inline-block font-medium",
        text_size(size),
        &caller_classes,
    ]);

    rsx! {
        span {
            role: "status",
            class: classes,
            style,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
            {text}
        }
    }
}

/// A loader in one of its looks: a spinner by default.
#[component]
pub fn Loader(
    #[props(default)] variant: LoaderVariant,
    #[props(default)] size: LoaderSize,
    /// The visible word of the `Text` variant, and the accessible name of
    /// the others.
    #[props(into)]
    text: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    match variant {
        LoaderVariant::Dots => rsx! {
            DotsLoader { size, label: text, class }
        },
        LoaderVariant::Pulse => rsx! {
            PulseDotLoader { size, label: text, class }
        },
        LoaderVariant::Bars => rsx! {
            BarsLoader { size, label: text, class }
        },
        LoaderVariant::Text => rsx! {
            TextLoader { size, text, class }
        },
        LoaderVariant::Spinner => rsx! {
            SpinnerLoader { size, label: text, class }
        },
    }
}
