use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, ElementNode, InViewOptions, Reveal, Target, Transition, map_range,
    offset_transform, use_in_view_within, use_reveal, use_scroll_progress,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
    children: Children,
    /// How the content arrives.
    #[prop(optional)]
    preset: ScrollAnimationPreset,
    /// How long it waits before it moves, in seconds.
    #[prop(optional)]
    delay: f64,
    /// The share of the content that must be in view, from 0 to 1.
    #[prop(default = 0.3)]
    amount: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The scrolling area it is seen in, instead of the window.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
) -> impl IntoView {
    let node = ElementNode::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let options = InViewOptions {
        root: container_ref,
        amount,
        once: true,
        ..InViewOptions::default()
    };
    let is_in_view = use_in_view_within(node, options);
    let reveal = Signal::derive(move || reveal_of(preset, delay, should_reduce_motion.get()));
    let style = use_reveal(reveal, is_in_view);

    view! {
        <div node_ref=node style=style class=move || class.get()>
            {children()}
        </div>
    }
}

/// A frame whose layer slides against the scroll while the frame crosses
/// the view. The layer is taller than the frame, so no edge ever shows.
/// Under reduced motion it holds still.
#[component]
pub fn ScrollParallax(
    children: Children,
    /// How far the layer goes each way, in pixels.
    #[prop(default = 40.0)]
    strength: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The class of the layer that slides.
    #[prop(into, optional)]
    layer_class: MaybeProp<String>,
    /// The scrolling area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
) -> impl IntoView {
    let frame = ElementNode::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let progress = use_scroll_progress(frame, container_ref, ["start end", "end start"]);
    let reach = strength.abs();
    let layer_offset = move || {
        if should_reduce_motion.get() {
            return 0.0;
        }
        map_range(progress.get(), [0.0, 1.0], [-strength, strength])
    };
    let layer_style = move || {
        let transform = offset_transform("translateY", layer_offset());
        format!("top:-{reach}px;bottom:-{reach}px;transform:{transform}")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative overflow-clip", &caller_class])
    };
    let layer_classes = move || {
        let caller_class = layer_class.get().unwrap_or_default();
        cn(&["absolute inset-x-0", &caller_class])
    };

    view! {
        <div node_ref=frame class=root_class>
            <div style=layer_style class=layer_classes>
                {children()}
            </div>
        </div>
    }
}
