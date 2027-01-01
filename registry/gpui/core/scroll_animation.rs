use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, InViewOptions, Reveal, ScrollContainer, Target, Transition, map_range,
    use_in_view_within, use_moving_value, use_reveal, use_scroll_through,
};
use ndekoui_gpui::prelude::*;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const CLIP_REVEAL_DURATION: f64 = 0.7;

#[allow(dead_code, reason = "an app uses only some of the presets")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAnimationPreset {
    #[default]
    FadeUp,
    ScaleIn,
    ClipReveal,
}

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

/// The clip has its own value: a target knows places, sizes and opacities.
const CLIP_REVEAL: Preset = Preset {
    hidden: Target::NONE,
    visible: Target::NONE,
    duration: CLIP_REVEAL_DURATION,
};

fn preset_of(preset: ScrollAnimationPreset) -> Preset {
    match preset {
        ScrollAnimationPreset::FadeUp => FADE_UP,
        ScrollAnimationPreset::ScaleIn => SCALE_IN,
        ScrollAnimationPreset::ClipReveal => CLIP_REVEAL,
    }
}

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

pub struct ScrollAnimation {
    key: Key,
    preset: ScrollAnimationPreset,
    delay: f64,
    amount: f64,
    look: Look,
    container_ref: Option<ScrollContainer>,
    children: Vec<AnyElement>,
}

component!(ScrollAnimation);
ndekoui_gpui::default_new!(ScrollAnimation);

impl ScrollAnimation {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            preset: ScrollAnimationPreset::default(),
            delay: 0.0,
            amount: 0.3,
            look: Look::new(),
            container_ref: None,
            children: Vec::new(),
        }
    }

    pub fn preset(mut self, preset: ScrollAnimationPreset) -> Self {
        self.preset = preset;
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    pub fn amount(mut self, amount: f64) -> Self {
        self.amount = amount;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Every box that clips the element counts, so there is nothing to tell.
    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }
}

impl ParentElement for ScrollAnimation {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollAnimation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let options = InViewOptions {
            amount: self.amount,
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let is_visible = view.is_in_view() || should_reduce_motion;
        let reveal = reveal_of(self.preset, self.delay, should_reduce_motion);
        let mut shown = use_reveal(window, cx, &reveal, is_visible);
        let is_clipped = self.preset == ScrollAnimationPreset::ClipReveal && !is_visible;
        let hidden = f64::from(u8::from(is_clipped));
        let mut opening = Transition::tween(CLIP_REVEAL_DURATION, EASE_OUT_STRONG);
        if should_reduce_motion {
            opening = Transition::Instant;
        }
        let hidden = use_moving_value(window, cx, hidden, &opening, 0.0);
        if hidden > 0.0 {
            shown = shown.clip(hidden as f32, 0.0, 0.0, 0.0);
        }
        div()
            .look(cn([self.look, shown]))
            .children(self.children)
            .carried(view)
    }
}

pub struct ScrollParallax {
    key: Key,
    strength: f64,
    look: Look,
    layer_look: Look,
    container_ref: Option<ScrollContainer>,
    children: Vec<AnyElement>,
}

component!(ScrollParallax);
ndekoui_gpui::default_new!(ScrollParallax);

impl ScrollParallax {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            strength: 40.0,
            look: Look::new(),
            layer_look: Look::new(),
            container_ref: None,
            children: Vec::new(),
        }
    }

    pub fn strength(mut self, strength: f64) -> Self {
        self.strength = strength;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn layer_look(mut self, layer_look: Look) -> Self {
        self.layer_look = layer_look;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }
}

impl ParentElement for ScrollParallax {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollParallax {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let through = use_scroll_through(window, cx, container, ["start end", "end start"]);
        let strength = self.strength;
        let reach = strength.abs();
        let mut offset = map_range(through.progress(), [0.0, 1.0], [-strength, strength]);
        if should_reduce_motion {
            offset = 0.0;
        }
        let top = offset - reach;
        let bottom = -offset - reach;
        let layer = Look::new()
            .absolute()
            .left_0()
            .right_0()
            .top(px(top as f32))
            .bottom(px(bottom as f32));
        let look = Look::new().relative().overflow_hidden();
        div()
            .look(cn([look, self.look]))
            .child(
                div()
                    .look(cn([layer, self.layer_look]))
                    .children(self.children),
            )
            .carried(through)
    }
}
