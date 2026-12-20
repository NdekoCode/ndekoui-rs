use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, InViewOptions, Reveal, ScrollContainer, Target, Transition, offset_transform,
    scroll_script, use_in_view_within, use_page_script, use_reveal,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

/// How the element arrives.
#[allow(dead_code, reason = "an app uses only some of the presets")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAnimationPreset {
    /// It fades in as it rises 16 pixels.
    #[default]
    FadeUp,
    /// It fades in as it grows from 96%.
    ScaleIn,
    /// It is uncovered from its bottom edge up.
    ClipReveal,
}

/// The two looks of a preset, and how long it takes, in seconds.
struct Preset {
    hidden: Target,
    visible: Target,
    duration: f64,
}

const FADE_UP: Preset = Preset {
    hidden: Target {
        opacity: Some(0.0),
        y: Some(16.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    duration: 0.5,
};

const SCALE_IN: Preset = Preset {
    hidden: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    duration: 0.5,
};

const CLIP_REVEAL: Preset = Preset {
    hidden: Target {
        css: &[("clip-path", "inset(100% 0% 0% 0%)")],
        ..Target::NONE
    },
    visible: Target {
        css: &[("clip-path", "inset(0% 0% 0% 0%)")],
        ..Target::NONE
    },
    duration: 0.7,
};

fn preset_of(preset: ScrollAnimationPreset) -> Preset {
    match preset {
        ScrollAnimationPreset::FadeUp => FADE_UP,
        ScrollAnimationPreset::ScaleIn => SCALE_IN,
        ScrollAnimationPreset::ClipReveal => CLIP_REVEAL,
    }
}

/// How the element moves. Under reduced motion both looks are the final
/// one, so it is drawn in place.
fn reveal_of(preset: ScrollAnimationPreset, delay: f64, should_reduce_motion: bool) -> Reveal {
    let Preset {
        hidden,
        visible,
        duration,
    } = preset_of(preset);
    if should_reduce_motion {
        return Reveal {
            hidden: visible,
            visible,
            transition: Some(Transition::Instant),
            delay: 0.0,
            skips_movement: true,
        };
    }
    Reveal {
        hidden,
        visible,
        transition: Some(Transition::tween(duration, EASE_OUT_STRONG)),
        delay,
        skips_movement: false,
    }
}

/// Brings its content in once, the first time enough of it is in view.
#[component]
pub fn ScrollAnimation(
    /// How the content arrives.
    #[props(default)]
    preset: ScrollAnimationPreset,
    /// How long it waits before it moves, in seconds.
    #[props(default)]
    delay: f64,
    /// The share of the content that must be in view, from 0 to 1.
    #[props(default = 0.3)]
    amount: f64,
    #[props(into)] class: Option<String>,
    /// The scrolling area it is seen in, instead of the window.
    container_ref: Option<ScrollContainer>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let view = use_in_view_within(InViewOptions {
        root: container_ref,
        amount,
        once: true,
        ..InViewOptions::default()
    });
    let reveal = reveal_of(preset, delay, should_reduce_motion());
    let style = use_reveal(&reveal, view.is_in_view());

    rsx! {
        div {
            "data-ndekoui-script": view.mark(),
            onmounted: move |event| view.on_mounted(event),
            style,
            class,
            {children}
        }
    }
}

/// Slides the layer while its frame crosses the view.
const SLIDE: &str = r#"
const reducesMotion = __REDUCED__;
const strength = __STRENGTH__;
const layer = element.firstElementChild;
if (reducesMotion) {
  layer.style.transform = 'none';
} else {
  followScroll(container, () => {
    const progress = progressThrough(element, ['start end', 'end start']);
    const offset = mapRange(progress, [0, 1], [-strength, strength]);
    layer.style.transform = offsetTransform('translateY', offset);
  });
}
"#;

/// A frame whose layer slides against the scroll while the frame crosses
/// the view. The layer is taller than the frame, so no edge ever shows.
/// Under reduced motion it holds still.
#[component]
pub fn ScrollParallax(
    /// How far the layer goes each way, in pixels.
    #[props(default = 40.0)]
    strength: f64,
    #[props(into)] class: Option<String>,
    /// The class of the layer that slides.
    #[props(into)]
    layer_class: Option<String>,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let body = SLIDE.replace("__REDUCED__", &reduced);
    let body = body.replace("__STRENGTH__", &strength.to_string());
    let source = scroll_script(container_ref, &body);
    let page = use_page_script(&source, |_: ()| {});
    let reach = strength.abs();
    let start = offset_transform("translateY", -strength);
    let layer_style = format!("top:-{reach}px;bottom:-{reach}px;transform:{start}");
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative overflow-clip", &caller_class]);
    let caller_layer_class = layer_class.unwrap_or_default();
    let layer_classes = cn(&["absolute inset-x-0", &caller_layer_class]);

    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            class: root_class,
            div { style: layer_style, class: layer_classes, {children} }
        }
    }
}
