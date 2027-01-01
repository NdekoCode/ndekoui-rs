#![allow(dead_code, reason = "a project uses only some of the presets")]

use ndekoui_gpui::motion::{
    CubicBezier, SpringOptions, Transition, use_entrance, use_moving_value,
};
use ndekoui_gpui::prelude::*;

const DEFAULT_STAGGER: f64 = 0.1;

const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const DEFAULT_MOVE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(500.0),
    damping: Some(25.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

const DEFAULT_SCALE: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatedGroupLook {
    pub opacity: Option<f64>,
    pub blur: Option<f64>,
    pub y: Option<f64>,
    pub scale: Option<f64>,
    pub rotate: Option<f64>,
    pub rotate_x: Option<f64>,
}

impl AnimatedGroupLook {
    pub const NONE: Self = Self {
        opacity: None,
        blur: None,
        y: None,
        scale: None,
        rotate: None,
        rotate_x: None,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimatedGroupVariant {
    pub hidden: AnimatedGroupLook,
    pub visible: AnimatedGroupLook,
    pub transition: Option<Transition>,
}

impl AnimatedGroupVariant {
    pub const NONE: Self = Self {
        hidden: AnimatedGroupLook::NONE,
        visible: AnimatedGroupLook::NONE,
        transition: None,
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimatedGroupVariants {
    pub container: Option<AnimatedGroupVariant>,
    pub item: Option<AnimatedGroupVariant>,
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

fn delay_of(index: usize, stagger: f64) -> f64 {
    let place = index as f64;
    place * stagger
}

/// How one part of the look goes from hidden to visible.
struct Part {
    hidden: Option<f64>,
    visible: Option<f64>,
    rest: f64,
    transition: Transition,
    delay: f64,
}

#[track_caller]
fn use_part(window: &mut Window, cx: &mut App, part: Part, is_visible: bool) -> f64 {
    let hidden = part.hidden.unwrap_or(part.rest);
    let visible = part.visible.unwrap_or(part.rest);
    let mut target = hidden;
    if is_visible {
        target = visible;
    }
    use_moving_value(window, cx, target, &part.transition, part.delay)
}

/// A box that shows itself, drawn at the present moment of its move.
struct ShownBox {
    key: Key,
    variant: AnimatedGroupVariant,
    is_visible: bool,
    delay: f64,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ShownBox);

impl RenderOnce for ShownBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let AnimatedGroupVariant {
            hidden,
            visible,
            transition,
        } = self.variant;
        let fade = transition.unwrap_or(DEFAULT_FADE);
        let mut slide = move_transition_of(&self.variant);
        let mut slide_delay = self.delay;
        if should_reduce_motion {
            slide = Transition::Instant;
            slide_delay = 0.0;
        }
        let fading = |hidden, visible, rest| Part {
            hidden,
            visible,
            rest,
            transition: fade,
            delay: self.delay,
        };
        let sliding = |hidden, visible, rest| Part {
            hidden,
            visible,
            rest,
            transition: slide,
            delay: slide_delay,
        };
        let is_visible = self.is_visible;
        let opacity = fading(hidden.opacity, visible.opacity, 1.0);
        let blur = fading(hidden.blur, visible.blur, 0.0);
        let y = sliding(hidden.y, visible.y, 0.0);
        let scale = sliding(hidden.scale, visible.scale, 1.0);
        let rotate = sliding(hidden.rotate, visible.rotate, 0.0);
        let rotate_x = sliding(hidden.rotate_x, visible.rotate_x, 0.0);
        let opacity = use_part(window, cx, opacity, is_visible);
        let blur = use_part(window, cx, blur, is_visible);
        let y = use_part(window, cx, y, is_visible);
        let scale = use_part(window, cx, scale, is_visible);
        let rotate = use_part(window, cx, rotate, is_visible);
        let rotate_x = use_part(window, cx, rotate_x, is_visible);
        // A box that tips backwards without perspective only looks lower.
        let tipped_height = rotate_x.to_radians().cos();
        let mut shown = Look::new();
        if opacity != 1.0 {
            shown = shown.opacity(opacity.clamp(0.0, 1.0) as f32);
        }
        if blur > 0.0 {
            shown = shown.blur(px(blur as f32));
        }
        if y != 0.0 {
            shown = shown.translate_y(px(y as f32));
        }
        let height_scale = scale * tipped_height;
        let is_full_size = scale == 1.0 && height_scale == 1.0;
        if !is_full_size {
            shown = shown.scale_x(scale as f32).scale_y(height_scale as f32);
        }
        if rotate != 0.0 {
            shown = shown.rotate(rotate as f32);
        }
        div().look(cn([self.look, shown])).children(self.children)
    }
}

pub struct AnimatedGroup {
    key: Key,
    items: Vec<AnyElement>,
    look: Look,
    variants: AnimatedGroupVariants,
    preset: AnimatedGroupPreset,
}

component!(AnimatedGroup);
ndekoui_gpui::default_new!(AnimatedGroup);

impl AnimatedGroup {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            look: Look::new(),
            variants: AnimatedGroupVariants::default(),
            preset: AnimatedGroupPreset::default(),
        }
    }

    pub fn items(mut self, items: Vec<AnyElement>) -> Self {
        self.items = items;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn variants(mut self, variants: AnimatedGroupVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn preset(mut self, preset: AnimatedGroupPreset) -> Self {
        self.preset = preset;
        self
    }
}

impl RenderOnce for AnimatedGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_entrance(window, cx).get();
        let container = self.variants.container.unwrap_or(FADE);
        let own_item = self.variants.item;
        let item = own_item.unwrap_or_else(|| self.preset.variant());
        let stagger = self.variants.stagger_children.unwrap_or(DEFAULT_STAGGER);
        let mut children = Vec::new();
        for (index, child) in self.items.into_iter().enumerate() {
            let shown = ShownBox {
                key: Key::here().named(index),
                variant: item,
                is_visible,
                delay: delay_of(index, stagger),
                look: Look::new(),
                children: vec![child],
            };
            children.push(shown.into_any_element());
        }
        ShownBox {
            key: Key::here(),
            variant: container,
            is_visible,
            delay: 0.0,
            look: self.look,
            children,
        }
    }
}
