#![allow(dead_code, reason = "a project uses only some of the presets")]

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{CubicBezier, SpringOptions, Transition};
use ndekoui_leptos::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

/// How long the group waits between two items, in seconds.
const DEFAULT_STAGGER: f64 = 0.1;

/// How motion moves an opacity or a filter when no transition is given.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// How motion moves an offset or a rotation when no transition is given.
const DEFAULT_MOVE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(500.0),
    damping: Some(25.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

/// How motion moves a scale when no transition is given.
const DEFAULT_SCALE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

/// A look of the group or of an item. A property left at `None` is not
/// written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatedGroupLook {
    pub opacity: Option<f64>,
    /// A blur radius in pixels, as motion's `filter: 'blur(4px)'`.
    pub blur: Option<f64>,
    /// A vertical offset in pixels.
    pub y: Option<f64>,
    pub scale: Option<f64>,
    /// A turn in degrees.
    pub rotate: Option<f64>,
    /// A turn around the horizontal axis, in degrees.
    pub rotate_x: Option<f64>,
}

impl AnimatedGroupLook {
    /// No property: a look starts from it with `..AnimatedGroupLook::NONE`.
    pub const NONE: Self = Self {
        opacity: None,
        blur: None,
        y: None,
        scale: None,
        rotate: None,
        rotate_x: None,
    };

    /// The transform motion writes for the look, without the parts at rest.
    fn transform(&self) -> Option<String> {
        let parts = [
            transform_part("translateY", self.y, 0.0, "px"),
            transform_part("scale", self.scale, 1.0, ""),
            transform_part("rotate", self.rotate, 0.0, "deg"),
            transform_part("rotateX", self.rotate_x, 0.0, "deg"),
        ];
        let has_transform = parts.iter().any(Option::is_some);
        if !has_transform {
            return None;
        }
        let functions: Vec<String> = parts
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect();
        if functions.is_empty() {
            return Some("none".to_string());
        }
        Some(functions.join(" "))
    }

    /// The look's declarations, in the order motion writes them.
    fn declarations(&self) -> Vec<String> {
        let mut declarations = Vec::new();
        if let Some(opacity) = self.opacity {
            declarations.push(format!("opacity:{opacity}"));
        }
        if let Some(blur) = self.blur {
            declarations.push(format!("filter:blur({blur}px)"));
        }
        if let Some(transform) = self.transform() {
            declarations.push(format!("transform:{transform}"));
        }
        declarations
    }
}

/// One function of a transform: `None` when the look does not set it, and
/// empty when it is at rest.
fn transform_part(name: &str, value: Option<f64>, rest: f64, unit: &str) -> Option<String> {
    let value = value?;
    if value == rest {
        return Some(String::new());
    }
    Some(format!("{name}({value}{unit})"))
}

/// How the group, or each of its items, comes in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatedGroupVariant {
    pub hidden: AnimatedGroupLook,
    pub visible: AnimatedGroupLook,
    /// The transition of every property, or motion's own for each one.
    pub transition: Option<Transition>,
}

impl AnimatedGroupVariant {
    /// Moves nothing.
    pub const NONE: Self = Self {
        hidden: AnimatedGroupLook::NONE,
        visible: AnimatedGroupLook::NONE,
        transition: None,
    };
}

/// The caller's own variants, in place of the preset's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimatedGroupVariants {
    /// How the group itself comes in. It fades when this is not given.
    pub container: Option<AnimatedGroupVariant>,
    /// How each item comes in.
    pub item: Option<AnimatedGroupVariant>,
    /// Seconds between two items, as `staggerChildren`: 0.1 when not given.
    pub stagger_children: Option<f64>,
}

const FADE: AnimatedGroupVariant = AnimatedGroupVariant {
    hidden: AnimatedGroupLook {
        opacity: Some(0.0),
        ..AnimatedGroupLook::NONE
    },
    visible: AnimatedGroupLook {
        opacity: Some(1.0),
        ..AnimatedGroupLook::NONE
    },
    transition: None,
};

/// A ready-made way for the items to come in, on top of a fade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimatedGroupPreset {
    #[default]
    Fade,
    Slide,
    Scale,
    Blur,
    BlurSlide,
    Zoom,
    Flip,
    Bounce,
    Rotate,
    Swing,
}

const fn spring(stiffness: f64, damping: f64) -> Option<Transition> {
    let options = SpringOptions {
        stiffness: Some(stiffness),
        damping: Some(damping),
        ..SpringOptions::NONE
    };
    Some(Transition::Spring(options))
}

fn offset_from(y: f64) -> AnimatedGroupVariant {
    let mut variant = FADE;
    variant.hidden.y = Some(y);
    variant.visible.y = Some(0.0);
    variant
}

fn scaled_from(scale: f64) -> AnimatedGroupVariant {
    let mut variant = FADE;
    variant.hidden.scale = Some(scale);
    variant.visible.scale = Some(1.0);
    variant
}

fn turned_from(rotate: f64) -> AnimatedGroupVariant {
    let mut variant = FADE;
    variant.hidden.rotate = Some(rotate);
    variant.visible.rotate = Some(0.0);
    variant
}

fn blurred(mut variant: AnimatedGroupVariant) -> AnimatedGroupVariant {
    variant.hidden.blur = Some(4.0);
    variant.visible.blur = Some(0.0);
    variant
}

fn flipped() -> AnimatedGroupVariant {
    let mut variant = FADE;
    variant.hidden.rotate_x = Some(-90.0);
    variant.visible.rotate_x = Some(0.0);
    variant
}

fn sprung(
    mut variant: AnimatedGroupVariant,
    transition: Option<Transition>,
) -> AnimatedGroupVariant {
    variant.transition = transition;
    variant
}

impl AnimatedGroupPreset {
    fn variant(self) -> AnimatedGroupVariant {
        match self {
            Self::Fade => FADE,
            Self::Slide => offset_from(20.0),
            Self::Scale => scaled_from(0.8),
            Self::Blur => blurred(FADE),
            Self::BlurSlide => blurred(offset_from(20.0)),
            Self::Zoom => sprung(scaled_from(0.5), spring(300.0, 20.0)),
            Self::Flip => sprung(flipped(), spring(300.0, 20.0)),
            Self::Bounce => sprung(offset_from(-50.0), spring(400.0, 10.0)),
            Self::Rotate => sprung(turned_from(-180.0), spring(200.0, 15.0)),
            Self::Swing => sprung(turned_from(-10.0), spring(300.0, 8.0)),
        }
    }
}

fn move_transition_of(variant: &AnimatedGroupVariant) -> Transition {
    if let Some(transition) = variant.transition {
        return transition;
    }
    let is_scaled = variant.visible.scale.is_some();
    if is_scaled {
        return DEFAULT_SCALE;
    }
    DEFAULT_MOVE
}

/// One entry of the `transition` property, `delay` seconds late.
fn delayed_entry(transition: &Transition, property: &str, delay: f64) -> String {
    let timing = transition.css_timing();
    let entry = timing.transition(property);
    let milliseconds = delay * MS_PER_SECOND;
    let rounded = milliseconds.round();
    format!("{entry} {rounded}ms")
}

/// The `transition` that brings `variant` in. Under reduced motion the
/// transform lands at once and the rest still moves.
fn transition_text_of(variant: &AnimatedGroupVariant, delay: f64, reduces_motion: bool) -> String {
    let fade = variant.transition.unwrap_or(DEFAULT_FADE);
    let mut entries = Vec::new();
    if variant.visible.opacity.is_some() {
        entries.push(delayed_entry(&fade, "opacity", delay));
    }
    if variant.visible.blur.is_some() {
        entries.push(delayed_entry(&fade, "filter", delay));
    }
    let has_transform = variant.visible.transform().is_some();
    let moves = has_transform && !reduces_motion;
    if moves {
        let transition = move_transition_of(variant);
        entries.push(delayed_entry(&transition, "transform", delay));
    }
    entries.join(", ")
}

/// The inline style of an element that plays `variant`, or `None` when it
/// has nothing to move.
fn style_of(
    variant: &AnimatedGroupVariant,
    is_visible: bool,
    delay: f64,
    reduces_motion: bool,
) -> Option<String> {
    if !is_visible {
        let hidden = variant.hidden.declarations();
        return (!hidden.is_empty()).then(|| hidden.join(";"));
    }
    let mut declarations = variant.visible.declarations();
    if declarations.is_empty() {
        return None;
    }
    let transition = transition_text_of(variant, delay, reduces_motion);
    declarations.push(format!("transition:{transition}"));
    Some(declarations.join(";"))
}

fn delay_of(index: usize, stagger: f64) -> f64 {
    let place = index as f64;
    place * stagger
}

/// A group whose items come in one after the other once the page has it.
/// Each item sits in a `<div>` of its own. Under reduced motion the items
/// fade in without moving.
#[component]
pub fn AnimatedGroup(
    /// The items, in order.
    items: Vec<AnyView>,
    /// Classes for the group.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The caller's own variants, in place of the preset's.
    #[prop(optional)]
    variants: AnimatedGroupVariants,
    /// How the items come in.
    #[prop(optional)]
    preset: AnimatedGroupPreset,
) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let is_visible = RwSignal::new(false);
    let root = NodeRef::<Div>::new();
    let container = variants.container.unwrap_or(FADE);
    let item = variants.item.unwrap_or_else(|| preset.variant());
    let stagger = variants.stagger_children.unwrap_or(DEFAULT_STAGGER);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(root) = root.get() else {
            return;
        };
        // Reading the page computes the hidden look, so the move starts
        // from it.
        let _ = root.get_bounding_client_rect();
        is_visible.set(true);
    });
    let rows = items
        .into_iter()
        .enumerate()
        .map(|(index, view)| {
            let delay = delay_of(index, stagger);
            let style = move || style_of(&item, is_visible.get(), delay, reduces_motion.get());
            view! { <div style=style>{view}</div> }
        })
        .collect_view();
    view! {
        <div
            node_ref=root
            class=move || class.get()
            style=move || style_of(&container, is_visible.get(), 0.0, reduces_motion.get())
        >
            {rows}
        </div>
    }
}
